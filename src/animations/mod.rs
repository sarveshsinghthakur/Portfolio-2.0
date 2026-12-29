//! Browser animation helpers. Everything here updates the DOM directly so the
//! Leptos reactive graph never re-renders on pointer or scroll frames.

pub mod constellation;
pub mod cursor;
pub mod parallax;
pub mod particles;
pub mod scroll;
pub mod transitions;
pub mod webgl;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Event, EventTarget, HtmlElement, KeyboardEvent, MediaQueryList, Window};

/// Holds cleanup callbacks. Dropping it removes every listener / observer /
/// animation frame registered by an initializer.
pub struct Cleanup(pub Vec<Box<dyn FnOnce()>>);

impl Cleanup {
    pub fn new() -> Self {
        Cleanup(Vec::new())
    }
}

impl Default for Cleanup {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        for f in self.0.drain(..) {
            f();
        }
    }
}

pub fn window() -> Window {
    web_sys::window().expect("browser window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("browser document")
}

pub fn reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

pub fn fine_pointer() -> bool {
    window()
        .match_media("(hover: hover) and (pointer: fine)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

pub fn desktop() -> bool {
    window()
        .match_media("(min-width: 1024px)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

pub fn small_screen() -> bool {
    window()
        .match_media("(max-width: 767px)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// Adds an event listener that receives the raw `web_sys::Event` (cast inside
/// the handler). Returns a guard that removes the listener when dropped.
pub struct ListenerGuard {
    target: EventTarget,
    event: String,
    closure: Closure<dyn FnMut(Event)>,
}

impl Drop for ListenerGuard {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(&self.event, self.closure.as_ref().unchecked_ref());
    }
}

pub fn listen<F>(target: &EventTarget, event: &str, handler: F) -> ListenerGuard
where
    F: FnMut(Event) + 'static,
{
    let closure = Closure::<dyn FnMut(Event)>::new(handler);
    let _ = target.add_event_listener_with_callback(event, closure.as_ref().unchecked_ref());
    ListenerGuard {
        target: target.clone(),
        event: event.to_string(),
        closure,
    }
}

pub fn add_listener<F>(target: &EventTarget, event: &str, handler: F) -> ListenerGuard
where
    F: FnMut(Event) + 'static,
{
    listen(target, event, handler)
}

pub fn listen_window<F>(event: &str, handler: F) -> ListenerGuard
where
    F: FnMut(Event) + 'static,
{
    listen(&window().unchecked_into::<EventTarget>(), event, handler)
}

/// Registers a local cleanup callback with the current reactive owner.
/// Leptos requires cleanup closures to be Send + Sync; browser handles are
/// thread-local, so the callback is wrapped in `SendWrapper` (safe because
/// WASM runs on one thread and cleanup runs on that same thread).
pub fn keep_until_cleanup(f: impl FnOnce() + 'static) {
    let wrapped = send_wrapper::SendWrapper::new(f);
    leptos::prelude::on_cleanup(move || drop(wrapped));
}

pub fn listen_media_change(mql: &MediaQueryList, handler: impl FnMut(Event) + 'static) -> ListenerGuard {
    let target: EventTarget = mql.clone().unchecked_into();
    listen(&target, "change", handler)
}

pub fn key_of(ev: &Event) -> String {
    ev.dyn_ref::<KeyboardEvent>()
        .map(|k| k.key())
        .unwrap_or_default()
}

pub fn pointer_xy(ev: &Event) -> (f64, f64, Option<EventTarget>) {
    ev.dyn_ref::<web_sys::PointerEvent>()
        .map(|p| (p.client_x() as f64, p.client_y() as f64, p.target()))
        .unwrap_or((0.0, 0.0, None))
}

/// One-shot timeout. The callback is leaked as a JS closure; it runs once.
pub fn set_timeout(ms: i32, f: impl FnOnce() + 'static) {
    let cb: JsValue = Closure::once_into_js(f);
    let func: &js_sys::Function = cb.unchecked_ref();
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(func, ms);
}

/// A cancellable requestAnimationFrame loop. The callback returns `true` to
/// keep running, or `false` to stop.
pub struct RafLoop {
    id: Rc<Cell<i32>>,
    alive: Rc<Cell<bool>>,
    _closure: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
}

impl Drop for RafLoop {
    fn drop(&mut self) {
        self.alive.set(false);
        let _ = window().cancel_animation_frame(self.id.get());
    }
}

pub fn raf_loop<F>(mut f: F) -> RafLoop
where
    F: FnMut(f64) -> bool + 'static,
{
    let alive = Rc::new(Cell::new(true));
    let id = Rc::new(Cell::new(0));
    let closure: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let c2 = closure.clone();
    let a2 = alive.clone();
    let i2 = id.clone();
    *closure.borrow_mut() = Some(Closure::new(move |t: f64| {
        if !a2.get() {
            return;
        }
        if !f(t) {
            a2.set(false);
            return;
        }
        let c3 = c2.borrow();
        if let Some(c) = c3.as_ref() {
            if a2.get() {
                if let Ok(nid) = window().request_animation_frame(c.as_ref().unchecked_ref()) {
                    i2.set(nid);
                }
            }
        }
    }));
    if let Some(c) = closure.borrow().as_ref() {
        if let Ok(nid) = window().request_animation_frame(c.as_ref().unchecked_ref()) {
            id.set(nid);
        }
    }
    RafLoop {
        id,
        alive,
        _closure: closure,
    }
}

pub fn html_el(el: &web_sys::Element) -> Option<HtmlElement> {
    el.dyn_ref::<HtmlElement>().cloned()
}

pub fn set_style(el: &web_sys::Element, prop: &str, value: &str) {
    if let Some(h) = html_el(el) {
        let _ = h.style().set_property(prop, value);
    }
}

pub fn add_class(el: &web_sys::Element, class: &str) {
    let _ = el.class_list().add_1(class);
}

pub fn remove_class(el: &web_sys::Element, class: &str) {
    let _ = el.class_list().remove_1(class);
}

pub fn toggle_class(el: &web_sys::Element, class: &str, on: bool) {
    if on {
        add_class(el, class);
    } else {
        remove_class(el, class);
    }
}

pub fn by_id(id: &str) -> Option<web_sys::Element> {
    document().get_element_by_id(id)
}

pub fn query_all(selector: &str) -> Vec<web_sys::Element> {
    document()
        .query_selector_all(selector)
        .ok()
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.item(i))
                .filter_map(|n| n.dyn_into::<web_sys::Element>().ok())
                .collect()
        })
        .unwrap_or_default()
}
