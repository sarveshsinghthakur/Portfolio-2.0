//! Scroll reveal, section progress tracking and viewport active-section state
//! using IntersectionObserver. No scroll-frame Leptos updates happen here.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Adds `.in` to every `.reveal` element when it enters the viewport.
pub fn init_reveals() -> Cleanup {
    let mut cleanup = Cleanup::new();
    if reduced_motion() {
        for el in query_all(".reveal") {
            add_class(&el, "in");
        }
        return cleanup;
    }
    let pending: Rc<RefCell<Vec<web_sys::Element>>> =
        Rc::new(RefCell::new(query_all(".reveal:not(.in)")));
    if pending.borrow().is_empty() {
        return cleanup;
    }
    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(move |entries: js_sys::Array, _obs| {
        for i in 0..entries.length() {
            if let Some(entry) = entries.get(i).dyn_ref::<web_sys::IntersectionObserverEntry>() {
                if entry.is_intersecting() {
                    if let Some(t) = entry.target().dyn_ref::<web_sys::Element>() {
                        add_class(t, "in");
                    }
                }
            }
        }
    });
    let init = web_sys::IntersectionObserverInit::new();
    init.set_root_margin("0px 0px -6% 0px");
    init.set_threshold(&js_sys::Array::of1(&0.06.into()));
    let io = web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init).ok();
    if let Some(io) = &io {
        for el in pending.borrow().iter() {
            let _ = io.observe(el);
        }
    }
    cleanup.0.push(Box::new(move || {
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
    }));
    cleanup
}

/// Updates `--watch` progress (0..1) on the `.watch-progress[data-watch=id]`
/// bars for each section id. Runs on scroll via requestAnimationFrame and
/// writes styles directly.
pub fn init_watch_progress(ids: Vec<String>) -> Cleanup {
    let mut cleanup = Cleanup::new();
    if ids.is_empty() {
        return cleanup;
    }
    let raf_pending = Rc::new(Cell::new(false));
    let ids = Rc::new(ids);
    let update: Rc<dyn Fn()> = {
        let raf_pending = raf_pending.clone();
        let ids = ids.clone();
        Rc::new(move || {
            raf_pending.set(false);
            let vh = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            for id in ids.iter() {
                if let Some(sec) = by_id(id) {
                    let r = sec.get_bounding_client_rect();
                    let seen = ((vh - r.top()) / (r.height() + vh * 0.25)).clamp(0.0, 1.0);
                    for bar in query_all(&format!(".watch-progress[data-watch=\"{id}\"]")) {
                        set_style(&bar, "transform", &format!("scaleX({})", seen.max(0.04)));
                    }
                }
            }
        })
    };
    let upd = update.clone();
    let u2 = update.clone();
    let raf2 = raf_pending.clone();
    let guard = listen_window("scroll", move |_| {
        if !raf2.get() {
            raf2.set(true);
            let u3 = u2.clone();
            set_timeout(32, move || u3());
        }
    });
    upd();
    cleanup.0.push(Box::new(move || drop(guard)));
    cleanup
}

/// Observes the given section ids and calls `on_active` with the id currently
/// closest to the middle of the viewport. Used by the navbar.
pub fn init_active_section(ids: Vec<String>, on_active: impl Fn(String) + 'static) -> Cleanup {
    let mut cleanup = Cleanup::new();
    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(move |entries: js_sys::Array, _obs| {
        for i in 0..entries.length() {
            if let Some(entry) = entries.get(i).dyn_ref::<web_sys::IntersectionObserverEntry>() {
                if entry.is_intersecting() {
                    if let Some(id) = entry.target().dyn_ref::<web_sys::Element>().map(|e| e.id()) {
                        if !id.is_empty() {
                            on_active(id);
                        }
                    }
                }
            }
        }
    });
    let init = web_sys::IntersectionObserverInit::new();
    init.set_root_margin("-45% 0px -50% 0px");
    let io = web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init).ok();
    if let Some(io) = &io {
        for id in &ids {
            if let Some(el) = by_id(id) {
                let _ = io.observe(&el);
            }
        }
    }
    cleanup.0.push(Box::new(move || {
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
    }));
    cleanup
}

/// Tracks `--reveal-y` on `[data-hero-scroll]` elements for the hero fade and
/// text/portrait scroll parallax. Writes CSS variables directly.
pub fn init_hero_scroll() -> Cleanup {
    let mut cleanup = Cleanup::new();
    if reduced_motion() {
        return cleanup;
    }
    let raf_pending = Rc::new(Cell::new(false));
    let rp2 = raf_pending.clone();
    let guard = listen_window("scroll", move |_| {
        if rp2.get() {
            return;
        }
        rp2.set(true);
        let rp3 = rp2.clone();
        set_timeout(16, move || {
            rp3.set(false);
            let hero = match by_id("hero") {
                Some(h) => h,
                None => return,
            };
            let h = hero.get_bounding_client_rect().height().max(1.0);
            let p = ((-hero.get_bounding_client_rect().top()) / h).clamp(0.0, 1.0);
            set_style(&hero, "--sy", &format!("{p:.4}"));
        });
    });
    cleanup.0.push(Box::new(move || drop(guard)));
    cleanup
}
