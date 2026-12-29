//! Custom cursor: a dot that grows into a labelled disc over elements with
//! `data-cursor="view|play|link|drag|close"`. Desktop + fine pointer only, off
//! for reduced motion. Position is written directly to the element style.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

fn label_for(mode: &str) -> &'static str {
    match mode {
        "view" => "VIEW",
        "play" => "▶",
        "link" => "↗",
        "drag" => "↔",
        "close" => "✕",
        _ => "",
    }
}

struct CursorState {
    mode: String,
    hovering: bool,
    visible: bool,
}

pub fn init() -> Cleanup {
    let mut cleanup = Cleanup::new();
    if !fine_pointer() || reduced_motion() {
        return cleanup;
    }
    let root = document()
        .document_element()
        .unwrap_or_else(|| document().body().unwrap().into());
    add_class(&root, "has-custom-cursor");

    let cursor = match by_id("cursor") {
        Some(c) => c,
        None => return cleanup,
    };
    let label = by_id("cursor-label");

    let state = Rc::new(RefCell::new(CursorState {
        mode: String::new(),
        hovering: false,
        visible: false,
    }));

    fn apply_classes(el: &web_sys::Element, st: &CursorState) {
        for m in ["view", "play", "link", "drag", "close"] {
            toggle_class(el, &format!("mode-{m}"), st.mode == m);
        }
        toggle_class(el, "hover-link", st.hovering && st.mode.is_empty());
        toggle_class(el, "visible", st.visible);
    }

    let cursor_c = cursor.clone();
    let label_c = label.clone();
    let state_c = state.clone();
    let move_guard = listen_window("pointermove", move |ev| {
        let (x, y, target) = pointer_xy(&ev);
        set_style(
            &cursor_c,
            "transform",
            &format!("translate3d({x}px,{y}px,0) translate(-50%,-50%)"),
        );
        let mut st = state_c.borrow_mut();
        st.visible = true;
        let mut new_mode = String::new();
        let mut new_hover = false;
        if let Some(t) = target {
            if let Some(el) = t.dyn_ref::<web_sys::Element>() {
                if let Ok(Some(tagged)) = el.closest("[data-cursor]") {
                    if let Some(v) = tagged.get_attribute("data-cursor") {
                        new_mode = v;
                    }
                } else if let Ok(Some(_)) = el.closest("a,button,[role='button']") {
                    new_hover = true;
                }
            }
        }
        if new_mode != st.mode {
            st.mode = new_mode;
            if let Some(l) = &label_c {
                l.set_text_content(Some(label_for(&st.mode)));
            }
        }
        st.hovering = new_hover;
        apply_classes(&cursor_c, &st);
    });
    cleanup.0.push(Box::new(move || drop(move_guard)));

    let c_leave = cursor.clone();
    let state_leave = state.clone();
    let leave_guard = listen_window("pointerout", move |ev| {
        let left = ev
            .dyn_ref::<web_sys::MouseEvent>()
            .map(|m| m.related_target().is_none())
            .unwrap_or(false);
        if left {
            let mut st = state_leave.borrow_mut();
            st.visible = false;
            apply_classes(&c_leave, &st);
        }
    });
    cleanup.0.push(Box::new(move || drop(leave_guard)));

    let c_down = cursor.clone();
    let down_guard = listen_window("pointerdown", move |_| {
        add_class(&c_down, "down");
    });
    cleanup.0.push(Box::new(move || drop(down_guard)));

    let c_up = cursor.clone();
    let up_guard = listen_window("pointerup", move |_| {
        remove_class(&c_up, "down");
    });
    cleanup.0.push(Box::new(move || drop(up_guard)));

    let root_cleanup = root.clone();
    let cursor_cleanup = cursor.clone();
    cleanup.0.push(Box::new(move || {
        remove_class(&root_cleanup, "has-custom-cursor");
        let _ = cursor_cleanup;
    }));
    cleanup
}
