//! Pointer-driven effects handled by one delegated listener:
//! hero parallax variables, `.magnetic` buttons and `.tilt` 3D cards.

use super::*;
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use std::rc::Rc;

pub fn init() -> Cleanup {
    let mut cleanup = Cleanup::new();
    if !fine_pointer() || reduced_motion() {
        return cleanup;
    }
    let mag_el: Rc<RefCell<Option<web_sys::Element>>> = Rc::new(RefCell::new(None));
    let tilt_el: Rc<RefCell<Option<web_sys::Element>>> = Rc::new(RefCell::new(None));
    let mag_c = mag_el.clone();
    let tilt_c = tilt_el.clone();

    let guard = listen_window("pointermove", move |ev| {
        let (x, y, target) = pointer_xy(&ev);
        let win_w = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);
        let win_h = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);

        let target_el = target.and_then(|t| t.dyn_ref::<web_sys::Element>().cloned());

        // Hero atmosphere parallax variables (CSS consumes them with transforms).
        if let Some(hero) = by_id("hero") {
            let nx = (x / win_w) * 2.0 - 1.0;
            let ny = (y / win_h) * 2.0 - 1.0;
            set_style(&hero, "--px", &format!("{nx:.4}"));
            set_style(&hero, "--py", &format!("{ny:.4}"));
        }

        let new_mag = target_el.as_ref().and_then(|el| el.closest(".magnetic").ok().flatten());
        let prev_mag = mag_c.borrow().clone();
        if prev_mag.as_ref().map(|e| e as *const _) != new_mag.as_ref().map(|e| e as *const _) {
            if let Some(p) = &prev_mag {
                set_style(p, "transform", "");
            }
            *mag_c.borrow_mut() = new_mag.clone();
        }
        if let Some(m) = &new_mag {
            if let Some(h) = html_el(m) {
                let r = h.get_bounding_client_rect();
                let dx = (x - (r.left() + r.width() / 2.0)) * 0.32;
                let dy = (y - (r.top() + r.height() / 2.0)) * 0.32;
                set_style(m, "transform", &format!("translate3d({dx:.2}px,{dy:.2}px,0)"));
            }
        }

        let new_tilt = target_el.as_ref().and_then(|el| el.closest(".tilt").ok().flatten());
        let prev_tilt = tilt_c.borrow().clone();
        if prev_tilt.as_ref().map(|e| e as *const _) != new_tilt.as_ref().map(|e| e as *const _) {
            if let Some(p) = &prev_tilt {
                set_style(p, "transform", "");
                set_style(p, "--mx", "50%");
                set_style(p, "--my", "50%");
            }
            *tilt_c.borrow_mut() = new_tilt.clone();
        }
        if let Some(t) = &new_tilt {
            if let Some(h) = html_el(t) {
                let r = h.get_bounding_client_rect();
                if r.width() > 0.0 && r.height() > 0.0 {
                    let px = ((x - r.left()) / r.width()).clamp(0.0, 1.0);
                    let py = ((y - r.top()) / r.height()).clamp(0.0, 1.0);
                    let max = t
                        .get_attribute("data-tilt")
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(6.0);
                    let rx = (0.5 - py) * 2.0 * max;
                    let ry = (px - 0.5) * 2.0 * max;
                    set_style(
                        t,
                        "transform",
                        &format!("perspective(1100px) rotateX({rx:.2}deg) rotateY({ry:.2}deg)"),
                    );
                    set_style(t, "--mx", &format!("{:.1}%", px * 100.0));
                    set_style(t, "--my", &format!("{:.1}%", py * 100.0));
                }
            }
        }
    });
    cleanup.0.push(Box::new(move || drop(guard)));

    let mag_c2 = mag_el.clone();
    let tilt_c2 = tilt_el.clone();
    let leave_guard = listen_window("pointerout", move |ev| {
        let left = ev
            .dyn_ref::<web_sys::MouseEvent>()
            .map(|m| m.related_target().is_none())
            .unwrap_or(false);
        if left {
            if let Some(p) = mag_c2.borrow_mut().take() {
                set_style(&p, "transform", "");
            }
            if let Some(p) = tilt_c2.borrow_mut().take() {
                set_style(&p, "transform", "");
            }
        }
    });
    cleanup.0.push(Box::new(move || drop(leave_guard)));
    cleanup
}
