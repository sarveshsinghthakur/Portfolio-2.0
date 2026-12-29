//! Lightweight drifting dust particles on a canvas. The loop pauses when the
//! canvas is off screen and is removed on unmount. Disabled for reduced motion.

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use web_sys::CanvasRenderingContext2d;

struct Dot {
    x: f64,
    y: f64,
    r: f64,
    vx: f64,
    vy: f64,
    a: f64,
    tw: f64,
}

fn make_dots(count: usize) -> Vec<Dot> {
    let mut seed: u64 = 0x9e3779b97f4a7c15;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed as f64) / (u64::MAX as f64)
    };
    (0..count)
        .map(|_| Dot {
            x: rnd(),
            y: rnd(),
            r: rnd() * 1.6 + 0.3,
            vx: (rnd() - 0.5) * 0.00012,
            vy: -rnd() * 0.00028 - 0.00006,
            a: rnd() * 0.6 + 0.15,
            tw: rnd() * std::f64::consts::TAU,
        })
        .collect()
}

fn start_loop(
    canvas: web_sys::HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    dots: Rc<RefCell<Vec<Dot>>>,
    color: &'static str,
) -> RafLoop {
    let last = Rc::new(Cell::new(0.0));
    let first = Rc::new(Cell::new(true));
    raf_loop(move |now| {
        let dt = if first.get() {
            first.set(false);
            last.set(now);
            16.0
        } else {
            let d = (now - last.get()).min(50.0);
            last.set(now);
            d
        };
        let w = canvas.client_width() as f64;
        let h = canvas.client_height() as f64;
        ctx.clear_rect(0.0, 0.0, w, h);
        if let Ok(mut list) = dots.try_borrow_mut() {
            for d in list.iter_mut() {
                d.x += d.vx * dt;
                d.y += d.vy * dt;
                d.tw += dt * 0.002;
                if d.y < -0.02 {
                    d.y = 1.02;
                    d.x = (d.x * 7.13 + 0.37).fract();
                }
                if d.x < -0.02 {
                    d.x = 1.02;
                }
                if d.x > 1.02 {
                    d.x = -0.02;
                }
                let alpha = d.a * (0.6 + 0.4 * d.tw.sin());
                ctx.set_fill_style_str(&format!("rgba({color},{alpha:.3})"));
                ctx.begin_path();
                let _ = ctx.arc_with_anticlockwise(d.x * w, d.y * h, d.r, 0.0, std::f64::consts::TAU, false);
                ctx.fill();
            }
        }
        true
    })
}

pub fn init(canvas_id: &'static str, count: usize, color: &'static str) -> Cleanup {
    let mut cleanup = Cleanup::new();
    if reduced_motion() {
        return cleanup;
    }
    let canvas = match by_id(canvas_id).and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok()) {
        Some(c) => c,
        None => return cleanup,
    };
    let ctx = match canvas.get_context("2d").ok().flatten().and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok()) {
        Some(c) => c,
        None => return cleanup,
    };
    let dpr = window().device_pixel_ratio().min(2.0).max(1.0);

    let resize_canvas = {
        let canvas = canvas.clone();
        let ctx = ctx.clone();
        Rc::new(move || {
            let w = canvas.client_width() as f64;
            let h = canvas.client_height() as f64;
            let _ = canvas.set_width((w * dpr).max(1.0) as u32);
            let _ = canvas.set_height((h * dpr).max(1.0) as u32);
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        })
    };
    resize_canvas();

    let dots = Rc::new(RefCell::new(make_dots(count)));
    let slot: Rc<RefCell<Option<RafLoop>>> = Rc::new(RefCell::new(None));
    let running = Rc::new(Cell::new(false));

    let start = {
        let canvas = canvas.clone();
        let ctx = ctx.clone();
        let dots = dots.clone();
        move || start_loop(canvas.clone(), ctx.clone(), dots.clone(), color)
    };

    let resize_for_listener = resize_canvas.clone();
    let resize_guard = listen_window("resize", move |_| resize_for_listener());

    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new({
        let running = running.clone();
        let slot = slot.clone();
        let start = start.clone();
        move |entries: js_sys::Array, _obs: web_sys::IntersectionObserver| {
            let entry = entries.get(0);
            let intersecting = entry
                .dyn_ref::<web_sys::IntersectionObserverEntry>()
                .map(|e| e.is_intersecting())
                .unwrap_or(false);
            if intersecting && !running.get() {
                running.set(true);
                *slot.borrow_mut() = Some(start());
            } else if !intersecting && running.get() {
                running.set(false);
                *slot.borrow_mut() = None;
            }
        }
    });
    let io = web_sys::IntersectionObserver::new(cb.as_ref().unchecked_ref()).ok();
    if let Some(io) = &io {
        let _ = io.observe(&canvas);
    }

    cleanup.0.push(Box::new(move || {
        drop(resize_guard);
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
        *slot.borrow_mut() = None;
    }));
    cleanup
}
