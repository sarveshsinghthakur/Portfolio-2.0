//! Native smooth scrolling and scroll locking helpers.

use super::*;
use web_sys::{ScrollBehavior, ScrollToOptions};

fn scroll_options(top: f64, smooth: bool) -> ScrollToOptions {
    let opts = ScrollToOptions::new();
    opts.set_top(top);
    opts.set_left(0.0);
    opts.set_behavior(if smooth && !reduced_motion() {
        ScrollBehavior::Smooth
    } else {
        ScrollBehavior::Auto
    });
    opts
}

pub fn scroll_to_y(top: f64, smooth: bool) {
    let y = top.max(0.0);
    let _ = window().scroll_to_with_scroll_to_options(&scroll_options(y, smooth));
}

/// Scrolls to an element by id, with an optional offset in pixels (negative
/// values leave room for the fixed navbar).
pub fn scroll_to_id(id: &str, offset: f64, smooth: bool) {
    if id == "top" {
        scroll_to_y(0.0, smooth);
        return;
    }
    if let Some(el) = by_id(id) {
        let rect = el.get_bounding_client_rect();
        let y = window().scroll_y().unwrap_or(0.0) + rect.top() + offset;
        scroll_to_y(y, smooth);
    }
}

pub fn scroll_to_top(smooth: bool) {
    scroll_to_y(0.0, smooth);
}

/// Locks or unlocks page scrolling. Idempotent: callers pass the desired
/// state, so overlays can never leave the page stuck in a locked state.
pub fn set_scroll_locked(locked: bool) {
    if let Some(root) = document().document_element() {
        if locked {
            add_class(&root, "scroll-locked");
        } else {
            remove_class(&root, "scroll-locked");
        }
    }
}
