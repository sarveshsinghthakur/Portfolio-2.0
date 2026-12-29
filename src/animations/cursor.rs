//! Custom cursor 2.0: a spring-followed dot and a trailing ring. The cursor
//! reads `data-cursor="view|play|link|drag|close"` from the hovered element.
//! Desktop + fine pointer only, off for reduced motion. All motion is written
//! directly to the DOM inside one rAF loop.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

fn label_for(mode: &str) -> &'static str {
    match mode {
        "view" => "VIEW",
        "play" => "PLAY",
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
    tx: f64,
    ty: f64,
    x: f64,
    y: f64,
    rx: f64,
    ry: f64,
    started: bool,
}

fn apply_classes(dot: &web_sys::Element, ring: Option<&web_sys::Element>, st: &CursorState) {
    for el in [Some(dot), ring].into_iter().flatten() {
        for m in ["view", "play", "link", "drag", "close"] {
            toggle_class(el, &format!("mode-{m}"), st.mode == m);
        }
        toggle_class(el, "hover-link", st.hovering && st.mode.is_empty());
        toggle_class(el, "visible", st.visible);
    }
}

fn write_pos(el: &web_sys::Element, x: f64, y: f64) {
    set_style(
        el,
        "transform",
        &format!("translate3d({x:.2}px,{y:.2}px,0) translate(-50%,-50%)"),
    );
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
    let ring = by_id("cursor-ring");
    let label = by_id("cursor-label");

    let state = Rc::new(RefCell::new(CursorState {
        mode: String::new(),
        hovering: false,
        visible: false,
        tx: 0.0,
        ty: 0.0,
        x: 0.0,
        y: 0.0,
        rx: 0.0,
        ry: 0.0,
        started: false,
    }));

    let cursor_c = cursor.clone();
    let ring_c = ring.clone();
    let label_c = label.clone();
    let state_c = state.clone();
    let move_guard = listen_window("pointermove", move |ev| {
        let (x, y, target) = pointer_xy(&ev);
        let mut st = state_c.borrow_mut();
        st.tx = x;
        st.ty = y;
        if !st.started {
            st.started = true;
            st.x = x;
            st.y = y;
            st.rx = x;
            st.ry = y;
        }
        st.visible = true;
        let mut new_mode = String::new();
        let mut new_hover = false;
        if let Some(t) = target {
            if let Some(el) = t.dyn_ref::<web_sys::Element>() {
                if let Ok(Some(tagged)) = el.closest("[data-cursor]") {
                    if let Some(v) = tagged.get_attribute("data-cursor") {
                        new_mode = v;
                    }
                } else if let Ok(Some(_)) = el.closest("a,button,[role='button'],input,textarea,select,label") {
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
        apply_classes(&cursor_c, ring_c.as_ref(), &st);
    });
    cleanup.0.push(Box::new(move || drop(move_guard)));

    let c_leave = cursor.clone();
    let r_leave = ring.clone();
    let state_leave = state.clone();
    let leave_guard = listen_window("pointerout", move |ev| {
        let left = ev
            .dyn_ref::<web_sys::MouseEvent>()
            .map(|m| m.related_target().is_none())
            .unwrap_or(false);
        if left {
            let mut st = state_leave.borrow_mut();
            st.visible = false;
            apply_classes(&c_leave, r_leave.as_ref(), &st);
        }
    });
    cleanup.0.push(Box::new(move || drop(leave_guard)));

    let c_down = cursor.clone();
    let r_down = ring.clone();
    let down_guard = listen_window("pointerdown", move |_| {
        add_class(&c_down, "down");
        if let Some(r) = &r_down {
            add_class(r, "down");
        }
    });
    cleanup.0.push(Box::new(move || drop(down_guard)));

    let c_up = cursor.clone();
    let r_up = ring.clone();
    let up_guard = listen_window("pointerup", move |_| {
        remove_class(&c_up, "down");
        if let Some(r) = &r_up {
            remove_class(r, "down");
        }
    });
    cleanup.0.push(Box::new(move || drop(up_guard)));

    // Spring interpolation: the dot follows quickly, the ring trails behind.
    let dot_loop = cursor.clone();
    let ring_loop = ring.clone();
    let state_loop = state.clone();
    let raf = raf_loop(move |_| {
        let mut st = state_loop.borrow_mut();
        if !st.started {
            return true;
        }
        st.x += (st.tx - st.x) * 0.38;
        st.y += (st.ty - st.y) * 0.38;
        st.rx += (st.tx - st.rx) * 0.16;
        st.ry += (st.ty - st.ry) * 0.16;
        write_pos(&dot_loop, st.x, st.y);
        if let Some(r) = &ring_loop {
            write_pos(r, st.rx, st.ry);
        }
        true
    });
    cleanup.0.push(Box::new(move || drop(raf)));

    let root_cleanup = root.clone();
    let cursor_cleanup = cursor.clone();
    cleanup.0.push(Box::new(move || {
        remove_class(&root_cleanup, "has-custom-cursor");
        let _ = cursor_cleanup;
    }));
    cleanup
}
