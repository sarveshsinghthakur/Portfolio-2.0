//! Lightweight WebGL ambient light shader used behind the hero. The effect is
//! isolated here, pauses when the canvas is off screen, and is skipped on
//! touch / small screens and for reduced motion (the CSS fallback remains).

use super::*;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{WebGlRenderingContext as GL, WebGlShader, WebGlUniformLocation};

const VERT: &str = "attribute vec2 a_pos; void main(){ gl_Position = vec4(a_pos, 0.0, 1.0); }";

const FRAG: &str = r#"
precision mediump float;
uniform float u_time;
uniform vec2 u_res;
uniform vec2 u_ptr;
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
void main(){
  vec2 p = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  vec2 mouse = (u_ptr - 0.5) * vec2(1.0, -1.0);
  float t = u_time * 0.11;
  float d1 = length(p - vec2(0.62, 0.18) - mouse * 0.14);
  float a1 = smoothstep(0.98, 0.0, d1);
  float wave = sin(p.x * 2.6 + t * 1.4 + sin(p.y * 3.0 + t) * 0.7) * 0.5 + 0.5;
  float wave2 = sin(p.y * 3.4 - t * 1.1 + p.x * 1.8) * 0.5 + 0.5;
  vec2 m2 = p + vec2(0.55, 0.35) - mouse * 0.07;
  float a2 = smoothstep(1.15, 0.0, length(m2));
  vec3 col = vec3(0.0);
  col += vec3(0.90, 0.07, 0.17) * a1 * (0.30 + 0.14 * wave);
  col += vec3(0.34, 0.10, 0.62) * a2 * 0.20 * wave2;
  col += vec3(1.0, 0.24, 0.35) * pow(a1, 3.0) * 0.20;
  col *= smoothstep(1.45, 0.25, length(p));
  col += (hash(gl_FragCoord.xy + u_time) - 0.5) / 255.0;
  gl_FragColor = vec4(col, 1.0);
}
"#;

fn compile(gl: &GL, kind: u32, src: &str) -> Option<WebGlShader> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Some(shader)
    } else {
        None
    }
}

pub fn init_ambient(canvas_id: &'static str) -> Cleanup {
    let mut cleanup = Cleanup::new();
    if reduced_motion() || small_screen() || !desktop() {
        return cleanup;
    }
    let canvas = match by_id(canvas_id).and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok()) {
        Some(c) => c,
        None => return cleanup,
    };
    let gl = match canvas
        .get_context("webgl")
        .ok()
        .flatten()
        .and_then(|ctx| ctx.dyn_into::<GL>().ok())
    {
        Some(g) => g,
        None => return cleanup,
    };

    let vs = match compile(&gl, GL::VERTEX_SHADER, VERT) {
        Some(s) => s,
        None => return cleanup,
    };
    let fs = match compile(&gl, GL::FRAGMENT_SHADER, FRAG) {
        Some(s) => s,
        None => return cleanup,
    };
    let program = match gl.create_program() {
        Some(p) => p,
        None => return cleanup,
    };
    gl.attach_shader(&program, &vs);
    gl.attach_shader(&program, &fs);
    gl.link_program(&program);
    if !gl
        .get_program_parameter(&program, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        return cleanup;
    }
    gl.use_program(Some(&program));

    let verts = js_sys::Float32Array::from(&[-1.0f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0][..]);
    let buffer = match gl.create_buffer() {
        Some(b) => b,
        None => return cleanup,
    };
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buffer));
    gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, verts.as_ref(), GL::STATIC_DRAW);
    let pos = gl.get_attrib_location(&program, "a_pos");
    if pos >= 0 {
        gl.enable_vertex_attrib_array(pos as u32);
        gl.vertex_attrib_pointer_with_i32(pos as u32, 2, GL::FLOAT, false, 0, 0);
    }

    let u_time: Option<WebGlUniformLocation> = gl.get_uniform_location(&program, "u_time");
    let u_res: Option<WebGlUniformLocation> = gl.get_uniform_location(&program, "u_res");
    let u_ptr: Option<WebGlUniformLocation> = gl.get_uniform_location(&program, "u_ptr");

    let resize = {
        let canvas = canvas.clone();
        let gl = gl.clone();
        move || {
            let dpr = window().device_pixel_ratio().min(1.5).max(1.0);
            let w = (canvas.client_width() as f64 * dpr).max(1.0) as u32;
            let h = (canvas.client_height() as f64 * dpr).max(1.0) as u32;
            let _ = canvas.set_width(w);
            let _ = canvas.set_height(h);
            gl.viewport(0, 0, w as i32, h as i32);
            if let Some(loc) = &u_res {
                gl.uniform2f(Some(loc), w as f32, h as f32);
            }
        }
    };
    resize();
    let resize_guard = {
        let resize = resize.clone();
        listen_window("resize", move |_| resize())
    };

    // Pointer in 0..1, smoothed in the loop.
    let ptr_target = Rc::new(Cell::new((0.5f64, 0.5f64)));
    let pt_c = ptr_target.clone();
    let ptr_guard = listen_window("pointermove", move |ev| {
        let (x, y, _) = pointer_xy(&ev);
        let w = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);
        let h = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0);
        pt_c.set(((x / w).clamp(0.0, 1.0), (y / h).clamp(0.0, 1.0)));
    });

    let start_time = Rc::new(Cell::new(None::<f64>));
    let ptr_cur = Rc::new(Cell::new((0.5f64, 0.5f64)));
    let make_loop = {
        let gl = gl.clone();
        move || {
            let start_time = start_time.clone();
            let ptr_target = ptr_target.clone();
            let ptr_cur = ptr_cur.clone();
            let u_time = u_time.clone();
            let u_ptr = u_ptr.clone();
            let gl = gl.clone();
            raf_loop(move |now| {
                let t0 = match start_time.get() {
                    Some(t) => t,
                    None => {
                        start_time.set(Some(now));
                        now
                    }
                };
                let secs = ((now - t0) / 1000.0) as f32;
                let (tx, ty) = ptr_target.get();
                let (mut cx, mut cy) = ptr_cur.get();
                cx += (tx - cx) * 0.06;
                cy += (ty - cy) * 0.06;
                ptr_cur.set((cx, cy));
                if let Some(loc) = &u_time {
                    gl.uniform1f(Some(loc), secs);
                }
                if let Some(loc) = &u_ptr {
                    gl.uniform2f(Some(loc), cx as f32, cy as f32);
                }
                gl.draw_arrays(GL::TRIANGLE_STRIP, 0, 4);
                true
            })
        }
    };

    let slot: Rc<std::cell::RefCell<Option<RafLoop>>> = Rc::new(std::cell::RefCell::new(None));
    let running = Rc::new(Cell::new(false));
    let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new({
        let slot = slot.clone();
        let running = running.clone();
        let make_loop = make_loop.clone();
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
        let _ = io.observe(&canvas);
    }
    if let Some(root) = document().document_element() {
        add_class(&root, "has-webgl");
    }

    cleanup.0.push(Box::new(move || {
        drop(resize_guard);
        drop(ptr_guard);
        *slot.borrow_mut() = None;
        drop(cb);
        if let Some(io) = io {
            io.disconnect();
        }
        if let Some(root) = document().document_element() {
            remove_class(&root, "has-webgl");
        }
    }));
    cleanup
}
