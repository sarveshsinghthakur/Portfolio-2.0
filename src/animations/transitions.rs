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

/// Global scroll engine: updates the top reading progress bar and shows or
/// hides the scroll-to-top button. Runs at most once per animation frame and
/// writes styles directly.
pub fn init_scroll_progress() -> Cleanup {
    let mut cleanup = Cleanup::new();
    let raf_pending = Rc::new(Cell::new(false));
    let update: Rc<dyn Fn()> = {
        let raf_pending = raf_pending.clone();
        Rc::new(move || {
            raf_pending.set(false);
            let doc = document();
            let root = doc.document_element();
            let body = doc.body();
            let scroll_h = root
                .as_ref()
                .map(|r| r.scroll_height() as f64)
                .unwrap_or(0.0)
                .max(body.as_ref().map(|b| b.scroll_height() as f64).unwrap_or(0.0));
            let vh = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            let y = window().scroll_y().unwrap_or(0.0).max(0.0);
            let max = (scroll_h - vh).max(1.0);
            let p = (y / max).clamp(0.0, 1.0);
            if let Some(bar) = by_id("scroll-progress-bar") {
                set_style(&bar, "transform", &format!("scaleX({p:.4})"));
            }
            if let Some(btn) = by_id("to-top") {
                toggle_class(&btn, "show", y > vh * 0.85);
            }
        })
    };
    let upd = update.clone();
    let u2 = update.clone();
    let rp2 = raf_pending.clone();
    let guard = listen_window("scroll", move |_| {
        if !rp2.get() {
            rp2.set(true);
            let u3 = u2.clone();
            set_timeout(16, move || u3());
        }
    });
    let u_resize = update.clone();
    let resize_guard = listen_window("resize", move |_| u_resize());
    upd();
    cleanup.0.push(Box::new(move || {
        drop(guard);
        drop(resize_guard);
    }));
    cleanup
}

/// Animates `[data-count]` numbers from 0 to their real value when they first
/// enter the viewport. The final value is already in the markup, so reduced
/// motion shows the real number immediately.
pub fn init_counters() -> Cleanup {
    let mut cleanup = Cleanup::new();
    let els = query_all("[data-count]");
    if els.is_empty() || reduced_motion() {
        return cleanup;
    }
    let loops: Rc<RefCell<Vec<RafLoop>>> = Rc::new(RefCell::new(Vec::new()));
    let loops_c = loops.clone();
    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
        move |entries: js_sys::Array, obs: web_sys::IntersectionObserver| {
            for i in 0..entries.length() {
                let entry_val = entries.get(i);
                let entry = match entry_val.dyn_ref::<web_sys::IntersectionObserverEntry>() {
                    Some(e) => e,
                    None => continue,
                };
                if !entry.is_intersecting() {
                    continue;
                }
                let target_el = entry.target();
                let target = match target_el.dyn_ref::<web_sys::Element>() {
                    Some(t) => t.clone(),
                    None => continue,
                };
                obs.unobserve(&target);
                let final_value: f64 = target
                    .get_attribute("data-count")
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(0.0);
                let el_c = target.clone();
                let start = Rc::new(Cell::new(0.0f64));
                let first = Rc::new(Cell::new(true));
                let start_c = start.clone();
                let first_c = first.clone();
                let raf = raf_loop(move |now| {
                    if first_c.get() {
                        first_c.set(false);
                        start_c.set(now);
                    }
                    let t = ((now - start_c.get()) / 1100.0).clamp(0.0, 1.0);
                    let eased = 1.0 - (1.0 - t).powi(3);
                    let value = (final_value * eased).round() as i64;
                    el_c.set_text_content(Some(&format!("{value}")));
                    t < 1.0
                });
                loops_c.borrow_mut().push(raf);
            }
        },
    );
    let init = web_sys::IntersectionObserverInit::new();
    init.set_threshold(&js_sys::Array::of1(&0.3.into()));
    let io = web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init).ok();
    if let Some(io) = &io {
        for el in &els {
            let _ = io.observe(el);
        }
    }
    cleanup.0.push(Box::new(move || {
        let _ = loops.borrow_mut().drain(..);
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
    }));
    cleanup
}
