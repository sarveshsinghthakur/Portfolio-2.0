//! Shared presentational helpers: section headings, magnetic wrapper, tilt
//! wrapper, reveal heading and horizontal rail arrow buttons.

use crate::animations::{add_listener, document, reduced_motion, window};
use crate::icons::Icon;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn SectionHeading(
    #[prop(into)] kicker: String,
    #[prop(into)] title: String,
    #[prop(optional, into)] aside: Option<String>,
    #[prop(default = "")] icon: &'static str,
) -> impl IntoView {
    let words: Vec<String> = title.split(' ').map(|w| format!("{w} ")).collect();
    view! {
        <div class="section-head">
            <div>
                <div class="kicker reveal">
                    <span class="kicker-line"></span>
                    {if !icon.is_empty() {
                        Some(view! { <span class="kicker-icon"><Icon name=icon/></span> })
                    } else {
                        None
                    }}
                    {kicker}
                </div>
                <h2 class="section-title reveal">
                    {words
                        .into_iter()
                        .enumerate()
                        .map(|(i, w)| {
                            view! {
                                <span class="word" style=format!("--i:{i}")>
                                    {w}
                                </span>
                            }
                        })
                        .collect_view()}
                </h2>
            </div>
            {aside.map(|a| view! { <p class="section-aside reveal">{a}</p> })}
        </div>
    }
}

#[component]
pub fn Magnetic(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    view! { <span class=format!("magnetic {class}")>{children()}</span> }
}

#[component]
pub fn Tilt(
    children: Children,
    #[prop(optional, default = 6.0)] max: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("tilt {class}") data-tilt=format!("{max}")>
            {children()}
            <div class="tilt-glare" aria-hidden="true"></div>
        </div>
    }
}

/// Desktop arrow controls for a horizontal rail. Hidden on touch (native swipe).
#[component]
pub fn RailButtons(rail_ref: NodeRef<html::Div>) -> impl IntoView {
    let can_left = RwSignal::new(false);
    let can_right = RwSignal::new(true);

    Effect::new(move |_| {
        let el = match rail_ref.get() {
            Some(el) => el,
            None => return,
        };
        let update_signal = move |el: &web_sys::HtmlElement, cl: RwSignal<bool>, cr: RwSignal<bool>| {
            let sl = el.scroll_left() as f64;
            let cw = el.client_width() as f64;
            let sw = el.scroll_width() as f64;
            cl.set(sl > 8.0);
            cr.set(sl + cw < sw - 8.0);
        };
        update_signal(&el, can_left, can_right);
        let el_c = el.clone();
        let rail_target: web_sys::EventTarget = el.clone().unchecked_into();
        let scroll_guard = add_listener(&rail_target, "scroll", move |_| {
            update_signal(&el_c, can_left, can_right);
        });
        let el_r = el.clone();
        let win_target: web_sys::EventTarget = window().unchecked_into();
        let resize_guard = add_listener(&win_target, "resize", move |_| {
            update_signal(&el_r, can_left, can_right);
        });
        crate::animations::keep_until_cleanup(move || {
            drop(scroll_guard);
            drop(resize_guard);
        });
    });

    let page = move |dir: f64| {
        if let Some(el) = rail_ref.get() {
            let target = el.scroll_left() as f64 + dir * el.client_width() as f64 * 0.8;
            el.set_scroll_left(target.max(0.0) as i32);
        }
    };

    view! {
        <Show when=move || can_left.get()>
            <button type="button" aria-label="Scroll left" class="rail-btn rail-btn-left" on:click=move |_| page(-1.0)>
                <Icon name="chevron-left"/>
            </button>
        </Show>
        <Show when=move || can_right.get()>
            <button type="button" aria-label="Scroll right" class="rail-btn rail-btn-right" on:click=move |_| page(1.0)>
                <Icon name="chevron-right"/>
            </button>
        </Show>
    }
}

/// True when the media query matches; updates when it changes.
pub fn use_media(query: &'static str) -> RwSignal<bool> {
    let matches_now = || {
        window()
            .match_media(query)
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false)
    };
    let sig = RwSignal::new(matches_now());
    let set = sig;
    Effect::new(move |_| {
        let mql = match window().match_media(query).ok().flatten() {
            Some(m) => m,
            None => return,
        };
        let mql_c = mql.clone();
        let target: web_sys::EventTarget = mql.clone().unchecked_into();
        let guard = add_listener(&target, "change", move |_| {
            set.set(mql_c.matches());
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });
    sig
}

pub fn prefers_reduced() -> bool {
    reduced_motion()
}

pub fn doc() -> web_sys::Document {
    document()
}

/// Focuses the element with the given id after mount (used by modals).
pub fn focus_id(id: &str) {
    if let Some(el) = document().get_element_by_id(id).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = el.focus();
    }
}
