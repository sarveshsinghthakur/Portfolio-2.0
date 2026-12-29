//! Interactive 3D skill constellation. Skill nodes (real DOM buttons) are
//! placed on a Fibonacci sphere and projected each frame; a canvas underneath
//! draws connection lines between nearby skills. Supports auto orbit, pointer
//! tilt, drag rotation, keyboard rotation, hover highlight, category dimming
//! and off-screen pausing. Direct DOM writes only — no Leptos rerenders.

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::CanvasRenderingContext2d;

const GOLDEN: f64 = 2.399_963_229_728_653;

fn sphere_points(count: usize) -> Vec<[f64; 3]> {
    let n = count.max(1);
    (0..n)
        .map(|i| {
            let y = 1.0 - (i as f64 / (n as f64 - 1.0).max(1.0)) * 2.0;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let theta = i as f64 * GOLDEN;
            [theta.cos() * r, y, theta.sin() * r]
        })
        .collect()
}

/// Initial on-screen offsets (pixels from stage center) for server-rendered
/// markup before the animation loop starts. Scale and opacity follow depth.
pub fn projected_positions(count: usize) -> Vec<(f64, f64, f64, f64)> {
    let pts = sphere_points(count);
    let radius = 170.0;
    pts.iter()
        .map(|p| {
            let persp = 1.0 / (1.0 - p[2] * 0.32);
            (
                p[0] * radius * persp,
                p[1] * radius * persp,
                persp * 0.92,
                0.35 + 0.65 * (p[2] + 1.0) / 2.0,
            )
        })
        .collect()
}

fn connections(pts: &[[f64; 3]]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for i in 0..pts.len() {
        for j in (i + 1)..pts.len() {
            let dx = pts[i][0] - pts[j][0];
            let dy = pts[i][1] - pts[j][1];
            let dz = pts[i][2] - pts[j][2];
            if dx * dx + dy * dy + dz * dz < 0.62 {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

pub fn init(stage_id: &'static str, canvas_id: &'static str, count: usize) -> Cleanup {
    let mut cleanup = Cleanup::new();
    let stage = match by_id(stage_id) {
        Some(s) => s,
        None => return cleanup,
    };
    let canvas = match by_id(canvas_id).and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok()) {
        Some(c) => c,
        None => return cleanup,
    };
    let ctx = match canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
    {
        Some(c) => c,
        None => return cleanup,
    };
    let nodes: Vec<web_sys::Element> = stage
        .query_selector_all("[data-constellation-node]")
        .ok()
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.item(i))
                .filter_map(|n| n.dyn_into::<web_sys::Element>().ok())
                .collect()
        })
        .unwrap_or_default();
    if nodes.is_empty() {
        return cleanup;
    }

    let pts = sphere_points(count.min(nodes.len()).max(1));
    let links = connections(&pts);
    let reduced = reduced_motion();

    let size = Rc::new(Cell::new((800.0f64, 560.0f64)));
    let resize = {
        let stage = stage.clone();
        let canvas = canvas.clone();
        let ctx = ctx.clone();
        let size = size.clone();
        move || {
            let w = stage.client_width() as f64;
            let h = stage.client_height() as f64;
            size.set((w.max(1.0), h.max(1.0)));
            let dpr = window().device_pixel_ratio().min(2.0).max(1.0);
            let _ = canvas.set_width((w * dpr).max(1.0) as u32);
            let _ = canvas.set_height((h * dpr).max(1.0) as u32);
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        }
    };

    let base_y = Rc::new(Cell::new(0.35f64));
    let base_x_target = Rc::new(Cell::new(-0.12f64));
    let cur_x = Rc::new(Cell::new(-0.12f64));
    let tilt_x = Rc::new(Cell::new(0.0f64));
    let tilt_y = Rc::new(Cell::new(0.0f64));
    let hovered = Rc::new(Cell::new(None::<usize>));
    let dragging = Rc::new(Cell::new(false));

    let base_x_render = base_x_target.clone();
    let base_x_move = base_x_target.clone();
    let base_x_key = base_x_target.clone();
    let base_y_down = base_y.clone();
    let render = {
        let nodes = nodes.clone();
        let pts = pts.clone();
        let links = links.clone();
        let ctx = ctx.clone();
        let size = size.clone();
        let cur_x = cur_x.clone();
        let tilt_y = tilt_y.clone();
        let base_y = base_y.clone();
        let hovered = hovered.clone();
        move |dt: f64| {
            let (w, h) = size.get();
            let r = (w.min(h) * 0.38).max(130.0);
            let cx = w / 2.0;
            let cy_screen = h / 2.0;

            if !reduced {
                base_y.set(base_y.get() + dt * 0.00013);
            }
            cur_x.set(cur_x.get() + (base_x_render.get() - cur_x.get()) * 0.08);
            let ax = cur_x.get();
            let ay = base_y.get() + tilt_y.get();
            let (sax, cax) = ax.sin_cos();
            let (say, cay) = ay.sin_cos();

            let mut projected: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(pts.len());
            for (i, p) in pts.iter().enumerate() {
                let x1 = p[0] * cay + p[2] * say;
                let z1 = -p[0] * say + p[2] * cay;
                let y1 = p[1] * cax - z1 * sax;
                let z2 = p[1] * sax + z1 * cax;
                let persp = 1.0 / (1.0 - z2 * 0.30);
                let sx = cx + x1 * r * persp;
                let sy = cy_screen + y1 * r * persp;
                let depth = (z2 + 1.0) * 0.5;
                let hot = hovered.get() == Some(i);
                let mut scale = persp * (0.72 + 0.28 * depth);
                if hot {
                    scale *= 1.34;
                }
                let mut opacity = 0.34 + 0.66 * depth;
                if let Some(el) = nodes.get(i) {
                    toggle_class(el, "far", depth < 0.45);
                    if el.class_list().contains("dim") {
                        opacity *= 0.16;
                    }
                }
                projected.push((sx, sy, scale, opacity));
                if let Some(el) = nodes.get(i) {
                    set_style(
                        el,
                        "transform",
                        &format!(
                            "translate(-50%,-50%) translate3d({:.1}px,{:.1}px,0) scale({:.3})",
                            sx - cx,
                            sy - cy_screen,
                            scale
                        ),
                    );
                    set_style(el, "opacity", &format!("{opacity:.2}"));
                    set_style(el, "z-index", &format!("{}", (depth * 100.0) as i32 + if hot { 120 } else { 0 }));
                }
            }

            // Connection lines.
            let _ = ctx.clear_rect(0.0, 0.0, w, h);
            ctx.set_line_width(1.0);
            for (i, j) in &links {
                let (pi, pj) = match (projected.get(*i), projected.get(*j)) {
                    (Some(a), Some(b)) => (a, b),
                    _ => continue,
                };
                let dim_i = nodes.get(*i).map(|n| n.class_list().contains("dim")).unwrap_or(false);
                let dim_j = nodes.get(*j).map(|n| n.class_list().contains("dim")).unwrap_or(false);
                let is_hot = hovered.get() == Some(*i) || hovered.get() == Some(*j);
                let mut alpha = ((pi.3 + pj.3) * 0.5) * 0.22;
                if dim_i || dim_j {
                    alpha *= 0.18;
                }
                if is_hot {
                    alpha = 0.72;
                    ctx.set_line_width(1.6);
                } else {
                    ctx.set_line_width(1.0);
                }
                ctx.set_stroke_style_str(&format!("rgba(255,80,105,{alpha:.3})"));
                ctx.begin_path();
                ctx.move_to(pi.0, pi.1);
                ctx.line_to(pj.0, pj.1);
                ctx.stroke();
            }
        }
    };

    resize();
    let render_rc = Rc::new(render);
    // First static frame.
    render_rc(16.0);

    if reduced {
        return cleanup;
    }

    // Listeners ------------------------------------------------------------
    let stage_move = stage.clone();
    let tilt_x_c = tilt_x.clone();
    let tilt_y_c = tilt_y.clone();
    let dragging_c = dragging.clone();
    let last_xy = Rc::new(Cell::new((0.0f64, 0.0f64)));
    let last_xy_move = last_xy.clone();
    let last_xy_down = last_xy.clone();
    let base_y_c = base_y.clone();
    let base_y_drag = base_y.clone();

    let move_guard = listen(&stage.clone().unchecked_into(), "pointermove", move |ev| {
        let (x, y, _) = pointer_xy(&ev);
        if dragging_c.get() {
            let (lx, ly) = last_xy_move.get();
            base_y_c.set(base_y_c.get() + (x - lx) * 0.0055);
            base_x_move.set(clamp(base_x_move.get() + (y - ly) * 0.0035, -0.85, 0.85));
            last_xy_move.set((x, y));
            return;
        }
        let r = stage_move.get_bounding_client_rect();
        if r.width() > 0.0 && r.height() > 0.0 {
            let nx = ((x - r.left()) / r.width() - 0.5) * 2.0;
            let ny = ((y - r.top()) / r.height() - 0.5) * 2.0;
            tilt_y_c.set(clamp(nx * 0.32, -0.32, 0.32));
            tilt_x_c.set(clamp(-ny * 0.22, -0.22, 0.22));
        }
    });
    cleanup.0.push(Box::new(move || drop(move_guard)));

    let hovered_over = hovered.clone();
    let over_guard = listen(&stage.clone().unchecked_into(), "pointerover", move |ev| {
        if let Some(t) = ev.target().and_then(|t| t.dyn_ref::<web_sys::Element>().cloned()) {
            if let Ok(Some(node)) = t.closest("[data-constellation-node]") {
                if let Some(v) = node.get_attribute("data-constellation-node") {
                    hovered_over.set(v.parse::<usize>().ok());
                }
            }
        }
    });
    cleanup.0.push(Box::new(move || drop(over_guard)));

    let hovered_out = hovered.clone();
    let stage_out = stage.clone();
    let out_guard = listen(&stage.clone().unchecked_into(), "pointerout", move |ev| {
        let left_stage = ev
            .dyn_ref::<web_sys::MouseEvent>()
            .and_then(|m| m.related_target())
            .and_then(|t| t.dyn_ref::<web_sys::Node>().map(|n| stage_out.contains(Some(n))))
            .map(|inside| !inside)
            .unwrap_or(true);
        if left_stage {
            hovered_out.set(None);
        }
    });
    cleanup.0.push(Box::new(move || drop(out_guard)));

    let stage_down = stage.clone();
    let dragging_down = dragging.clone();
    let down_guard = listen(&stage.clone().unchecked_into(), "pointerdown", move |ev| {
        let (x, y, _) = pointer_xy(&ev);
        last_xy_down.set((x, y));
        base_y_drag.set(base_y_down.get());
        dragging_down.set(true);
        add_class(&stage_down, "dragging");
    });
    cleanup.0.push(Box::new(move || drop(down_guard)));

    let end_drag = {
        let stage = stage.clone();
        let dragging = dragging.clone();
        let tilt_x = tilt_x.clone();
        let tilt_y = tilt_y.clone();
        move || {
            if dragging.get() {
                dragging.set(false);
                remove_class(&stage, "dragging");
            }
            tilt_x.set(0.0);
            tilt_y.set(0.0);
        }
    };
    let end_up = end_drag.clone();
    let up_guard = listen_window("pointerup", move |_| end_up());
    cleanup.0.push(Box::new(move || drop(up_guard)));
    let end_cancel = end_drag.clone();
    let cancel_guard = listen(&stage.clone().unchecked_into(), "pointercancel", move |_| end_cancel());
    cleanup.0.push(Box::new(move || drop(cancel_guard)));
    let end_leave = end_drag.clone();
    let leave_guard = listen(&stage.clone().unchecked_into(), "pointerleave", move |_| end_leave());
    cleanup.0.push(Box::new(move || drop(leave_guard)));

    let base_y_key = base_y.clone();
    let cur_x_key = cur_x.clone();
    let key_guard = listen(&stage.clone().unchecked_into(), "keydown", move |ev| {
        let key = key_of(&ev);
        let delta = match key.as_str() {
            "ArrowLeft" => {
                base_y_key.set(base_y_key.get() - 0.16);
                true
            }
            "ArrowRight" => {
                base_y_key.set(base_y_key.get() + 0.16);
                true
            }
            "ArrowUp" => {
                cur_x_key.set(clamp(cur_x_key.get() - 0.12, -0.85, 0.85));
                base_x_key.set(clamp(cur_x_key.get(), -0.85, 0.85));
                true
            }
            "ArrowDown" => {
                cur_x_key.set(clamp(cur_x_key.get() + 0.12, -0.85, 0.85));
                base_x_key.set(clamp(cur_x_key.get(), -0.85, 0.85));
                true
            }
            _ => false,
        };
        if delta {
            ev.prevent_default();
        }
    });
    cleanup.0.push(Box::new(move || drop(key_guard)));

    let resize_listener = {
        let resize = resize.clone();
        listen_window("resize", move |_| resize())
    };
    cleanup.0.push(Box::new(move || drop(resize_listener)));

    // Visibility-based pause + rAF loop.
    let slot: Rc<RefCell<Option<RafLoop>>> = Rc::new(RefCell::new(None));
    let running = Rc::new(Cell::new(false));
    let make_loop = {
        let render_rc = render_rc.clone();
        move || {
            let render_c = render_rc.clone();
            let last = Rc::new(Cell::new(0.0f64));
            let first = Rc::new(Cell::new(true));
            raf_loop(move |now| {
                let dt = if first.get() {
                    first.set(false);
                    last.set(now);
                    16.0
                } else {
                    let d = (now - last.get()).min(48.0);
                    last.set(now);
                    d
                };
                render_c(dt);
                true
            })
        }
    };
    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new({
        let slot = slot.clone();
        let running = running.clone();
        move |entries: js_sys::Array, _obs: web_sys::IntersectionObserver| {
            let intersecting = entries
                .get(0)
                .dyn_ref::<web_sys::IntersectionObserverEntry>()
                .map(|e| e.is_intersecting())
                .unwrap_or(false);
            if intersecting && !running.get() {
                running.set(true);
                *slot.borrow_mut() = Some(make_loop());
            } else if !intersecting && running.get() {
                running.set(false);
                *slot.borrow_mut() = None;
            }
        }
    });
    let io = web_sys::IntersectionObserver::new(cb.as_ref().unchecked_ref()).ok();
    if let Some(io) = &io {
        let _ = io.observe(&stage);
    }
    cleanup.0.push(Box::new(move || {
        *slot.borrow_mut() = None;
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
    }));
    cleanup
}
