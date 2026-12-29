//! Pointer-driven 3D effects handled by one delegated listener and one rAF
//! loop: hero parallax variables, `.magnetic` buttons, `.tilt` cards and
//! `.spotlight` light-following surfaces. Values are interpolated (spring-like
//! easing) and written directly to element styles, so the Leptos tree never
//! re-renders on pointer frames.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

#[derive(Default)]
struct ParallaxState {
    // Hero pointer variables (normalized -1..1).
    hero_tx: f64,
    hero_ty: f64,
    hero_cx: f64,
    hero_cy: f64,
    // Magnetic element.
    mag_el: Option<web_sys::Element>,
    mag_tx: f64,
    mag_ty: f64,
    mag_cx: f64,
    mag_cy: f64,
    // Tilt card.
    tilt_el: Option<web_sys::Element>,
    tilt_tx: f64,
    tilt_ty: f64,
    tilt_cx: f64,
    tilt_cy: f64,
    glare_tx: f64,
    glare_ty: f64,
    glare_cx: f64,
    glare_cy: f64,
    // Spotlight surface.
    spot_el: Option<web_sys::Element>,
    spot_tx: f64,
    spot_ty: f64,
    spot_cx: f64,
    spot_cy: f64,
}

fn clear_targets(st: &mut ParallaxState) {
    st.mag_el = None;
    st.mag_tx = 0.0;
    st.mag_ty = 0.0;
    st.tilt_el = None;
    st.tilt_tx = 0.0;
    st.tilt_ty = 0.0;
    st.spot_el = None;
    st.spot_tx = 0.0;
    st.spot_ty = 0.0;
}

pub fn init() -> Cleanup {
    let mut cleanup = Cleanup::new();
    if !fine_pointer() || reduced_motion() {
        return cleanup;
    }
    let state = Rc::new(RefCell::new(ParallaxState::default()));

    let state_move = state.clone();
    let guard = listen_window("pointermove", move |ev| {
        let (x, y, target) = pointer_xy(&ev);
        let win_w = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);
        let win_h = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);
        let target_el = target.and_then(|t| t.dyn_ref::<web_sys::Element>().cloned());
        let mut st = state_move.borrow_mut();

        // Hero atmosphere parallax variables (CSS consumes them with transforms).
        st.hero_tx = (x / win_w) * 2.0 - 1.0;
        st.hero_ty = (y / win_h) * 2.0 - 1.0;

        // Magnetic buttons.
        let new_mag = target_el.as_ref().and_then(|el| el.closest(".magnetic").ok().flatten());
        match &new_mag {
            Some(m) => {
                if let Some(h) = html_el(m) {
                    let r = h.get_bounding_client_rect();
                    st.mag_tx = (x - (r.left() + r.width() / 2.0)) * 0.32;
                    st.mag_ty = (y - (r.top() + r.height() / 2.0)) * 0.32;
                }
                st.mag_el = Some(m.clone());
            }
            None => {
                st.mag_el = None;
                st.mag_tx = 0.0;
                st.mag_ty = 0.0;
            }
        }

        // Tilt cards.
        let new_tilt = target_el.as_ref().and_then(|el| el.closest(".tilt").ok().flatten());
        match &new_tilt {
            Some(t) => {
                if let Some(h) = html_el(t) {
                    let r = h.get_bounding_client_rect();
                    if r.width() > 0.0 && r.height() > 0.0 {
                        let px = ((x - r.left()) / r.width()).clamp(0.0, 1.0);
                        let py = ((y - r.top()) / r.height()).clamp(0.0, 1.0);
                        let max = t
                            .get_attribute("data-tilt")
                            .and_then(|v| v.parse::<f64>().ok())
                            .unwrap_or(6.0);
                        st.tilt_tx = (0.5 - py) * 2.0 * max;
                        st.tilt_ty = (px - 0.5) * 2.0 * max;
                        st.glare_tx = px * 100.0;
                        st.glare_ty = py * 100.0;
                    }
                }
                st.tilt_el = Some(t.clone());
            }
            None => {
                st.tilt_el = None;
                st.tilt_tx = 0.0;
                st.tilt_ty = 0.0;
            }
        }

        // Spotlight surfaces (cards, panels).
        let new_spot = target_el.as_ref().and_then(|el| el.closest(".spotlight").ok().flatten());
        match &new_spot {
            Some(s) => {
                if let Some(h) = html_el(s) {
                    let r = h.get_bounding_client_rect();
                    if r.width() > 0.0 && r.height() > 0.0 {
                        st.spot_tx = ((x - r.left()) / r.width()).clamp(0.0, 1.0) * 100.0;
                        st.spot_ty = ((y - r.top()) / r.height()).clamp(0.0, 1.0) * 100.0;
                    }
                }
                st.spot_el = Some(s.clone());
            }
            None => {
                st.spot_el = None;
                st.spot_tx = 50.0;
                st.spot_ty = 50.0;
            }
        }
    });
    cleanup.0.push(Box::new(move || drop(guard)));

    // Reset targets when the pointer leaves the window.
    let state_leave = state.clone();
    let leave_guard = listen_window("pointerout", move |ev| {
        let left = ev
            .dyn_ref::<web_sys::MouseEvent>()
            .map(|m| m.related_target().is_none())
            .unwrap_or(false);
        if left {
            let mut st = state_leave.borrow_mut();
            st.hero_tx = 0.0;
            st.hero_ty = 0.0;
            clear_targets(&mut st);
        }
    });
    cleanup.0.push(Box::new(move || drop(leave_guard)));

    // Smooth interpolation loop.
    let state_loop = state.clone();
    let raf = raf_loop(move |_| {
        let mut st = state_loop.borrow_mut();

        // Hero.
        st.hero_cx += (st.hero_tx - st.hero_cx) * 0.08;
        st.hero_cy += (st.hero_ty - st.hero_cy) * 0.08;
        if let Some(hero) = by_id("hero") {
            set_style(&hero, "--px", &format!("{:.4}", st.hero_cx));
            set_style(&hero, "--py", &format!("{:.4}", st.hero_cy));
        }

        // Magnetic.
        let mag_el = match &st.mag_el {
            Some(el) if el.is_connected() => Some(el.clone()),
            Some(_) => {
                st.mag_el = None;
                None
            }
            None => None,
        };
        st.mag_cx += (st.mag_tx - st.mag_cx) * 0.16;
        st.mag_cy += (st.mag_ty - st.mag_cy) * 0.16;
        if let Some(m) = mag_el {
            if st.mag_cx.abs() < 0.05 && st.mag_cy.abs() < 0.05 && st.mag_tx == 0.0 && st.mag_ty == 0.0 {
                set_style(&m, "transform", "");
            } else {
                set_style(
                    &m,
                    "transform",
                    &format!("translate3d({:.2}px,{:.2}px,0)", st.mag_cx, st.mag_cy),
                );
            }
        }

        // Tilt.
        let tilt_el = match &st.tilt_el {
            Some(el) if el.is_connected() => Some(el.clone()),
            Some(_) => {
                st.tilt_el = None;
                None
            }
            None => None,
        };
        st.tilt_cx += (st.tilt_tx - st.tilt_cx) * 0.14;
        st.tilt_cy += (st.tilt_ty - st.tilt_cy) * 0.14;
        st.glare_cx += (st.glare_tx - st.glare_cx) * 0.2;
        st.glare_cy += (st.glare_ty - st.glare_cy) * 0.2;
        if let Some(t) = tilt_el {
            if st.tilt_cx.abs() < 0.02
                && st.tilt_cy.abs() < 0.02
                && st.tilt_tx == 0.0
                && st.tilt_ty == 0.0
            {
                set_style(&t, "transform", "");
            } else {
                set_style(
                    &t,
                    "transform",
                    &format!(
                        "perspective(1100px) rotateX({:.2}deg) rotateY({:.2}deg)",
                        st.tilt_cx, st.tilt_cy
                    ),
                );
            }
            set_style(&t, "--mx", &format!("{:.1}%", st.glare_cx));
            set_style(&t, "--my", &format!("{:.1}%", st.glare_cy));
        }

        // Spotlight.
        let spot_el = match &st.spot_el {
            Some(el) if el.is_connected() => Some(el.clone()),
            Some(_) => {
                st.spot_el = None;
                None
            }
            None => None,
        };
        st.spot_cx += (st.spot_tx - st.spot_cx) * 0.14;
        st.spot_cy += (st.spot_ty - st.spot_cy) * 0.14;
        if let Some(s) = spot_el {
            set_style(&s, "--sx", &format!("{:.1}%", st.spot_cx));
            set_style(&s, "--sy", &format!("{:.1}%", st.spot_cy));
        }
        true
    });
    cleanup.0.push(Box::new(move || drop(raf)));
    cleanup
}
