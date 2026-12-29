use crate::animations::transitions::init_reveals;
use crate::animations::{add_listener, key_of, listen_window, set_style, window};
use crate::app::AppState;
use crate::components::fx::{use_media, Tilt};
use crate::components::poster::ProjectArt;
use crate::data::{series, Project};
use crate::icons::{skill_icon, Icon};
use leptos::html;
use leptos::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

/// ORIGINALS — pinned horizontal scroll on desktop (pointer + motion allowed),
/// native swipe rail on small screens and for reduced motion.
#[component]
pub fn Originals(state: AppState) -> impl IntoView {
    let desktop = use_media("(min-width: 1024px)");
    let reduced = use_media("(prefers-reduced-motion: reduce)");
    view! {
        {move || {
            if desktop.get() && !reduced.get() {
                view! { <PinnedOriginals state=state/> }.into_any()
            } else {
                view! { <RailOriginals state=state/> }.into_any()
            }
        }}
    }
}

#[component]
fn OriginalsIntro() -> impl IntoView {
    let projects = &series().projects;
    let count = projects.len();
    let first_year = projects.first().map(|p| p.year.clone()).unwrap_or_default();
    view! {
        <div class="originals-intro">
            <p class="kicker">
                <span class="kicker-line"></span>
                <span class="kicker-icon"><Icon name="film"/></span>
                {format!("{count} Originals · {first_year}")}
            </p>
            <h2 class="originals-title">"ORIGINALS"</h2>
            <p class="originals-desc">
                {format!(
                    "A catalogue of {count} productions from the resume and GitHub — full-stack platforms, AI systems and data science tools. Open any title for the full story."
                )}
            </p>
            <p class="originals-hint">"SCROLL TO BROWSE"<Icon name="arrow-right"/></p>
        </div>
    }
}

#[component]
fn OriginalsOutro() -> impl IntoView {
    let github = series().profile.links.github.clone();
    view! {
        <a
            class="originals-outro"
            href=github
            target="_blank"
            rel="noreferrer"
            data-cursor="link"
        >
            <span class="outro-arrow"><Icon name="github"/><Icon name="arrow-up-right"/></span>
            <span class="outro-title">"More on GitHub"</span>
            <span class="outro-sub">"github.com/sarveshsinghthakur"</span>
        </a>
    }
}

#[component]
fn PinnedOriginals(state: AppState) -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let track = NodeRef::<html::Div>::new();
    let bar = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        let (wrap_el, track_el, bar_el) = match (wrap.get(), track.get(), bar.get()) {
            (Some(w), Some(t), Some(b)) => (w, t, b),
            _ => return,
        };
        let dist = Rc::new(Cell::new(0.0f64));

        let measure = {
            let wrap_el = wrap_el.clone();
            let track_el = track_el.clone();
            let dist = dist.clone();
            move || {
                let vh = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
                let vw = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
                let d = (track_el.scroll_width() as f64 - vw).max(0.0);
                dist.set(d);
                let w: &web_sys::Element = wrap_el.as_ref();
                set_style(w, "height", &format!("calc({vh:.0}px + {d:.0}px)"));
            }
        };
        measure();

        let apply = {
            let wrap_el = wrap_el.clone();
            let track_el = track_el.clone();
            let bar_el = bar_el.clone();
            let dist = dist.clone();
            move || {
                let vh = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
                let rect = wrap_el.get_bounding_client_rect();
                let total = (rect.height() - vh).max(1.0);
                let p = ((-rect.top()) / total).clamp(0.0, 1.0);
                let t: &web_sys::Element = track_el.as_ref();
                let b: &web_sys::Element = bar_el.as_ref();
                set_style(t, "transform", &format!("translate3d({:.1}px,0,0)", -p * dist.get()));
                set_style(b, "transform", &format!("scaleX({p:.4})"));
            }
        };
        apply();

        let apply_scroll = apply.clone();
        let raf_flag = Rc::new(Cell::new(false));
        let rf = raf_flag.clone();
        let scroll_guard = listen_window("scroll", move |_| {
            if rf.get() {
                return;
            }
            rf.set(true);
            let a = apply_scroll.clone();
            let rf2 = rf.clone();
            crate::animations::set_timeout(16, move || {
                rf2.set(false);
                a();
            });
        });
        let measure_resize = measure.clone();
        let apply_resize = apply.clone();
        let win: web_sys::EventTarget = window().unchecked_into();
        let resize_guard = add_listener(&win, "resize", move |_| {
            measure_resize();
            apply_resize();
        });
        crate::animations::keep_until_cleanup(move || {
            drop(scroll_guard);
            drop(resize_guard);
        });
    });

    let projects = series().projects.clone();
    view! {
        <div class="originals-pin" node_ref=wrap>
            <div class="originals-sticky">
                <div class="originals-glow" aria-hidden="true"></div>
                <div class="originals-track" node_ref=track data-cursor="drag">
                    <OriginalsIntro/>
                    {projects
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| view! { <ProjectCard project=p index=i state=state/> })
                        .collect_view()}
                    <OriginalsOutro/>
                </div>
                <div class="originals-progress gutter">
                    <span class="originals-progress-label"><Icon name="film"/>"ORIGINALS"</span>
                    <div class="originals-bar">
                        <div class="originals-bar-fill" node_ref=bar></div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn RailOriginals(state: AppState) -> impl IntoView {
    Effect::new(move |_| {
        let cleanup = init_reveals();
        crate::animations::keep_until_cleanup(move || drop(cleanup));
    });
    let projects = series().projects.clone();
    view! {
        <div class="originals-rail-wrap">
            <div class="gutter originals-intro-wrap">
                <OriginalsIntro/>
            </div>
            <div class="rail gutter originals-rail">
                {projects
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| view! { <ProjectCard project=p index=i state=state/> })
                    .collect_view()}
                <OriginalsOutro/>
            </div>
        </div>
    }
}

#[component]
fn ProjectCard(project: Project, index: usize, state: AppState) -> impl IntoView {
    let art_project = project.clone();
    let aria = format!("Open {}", project.title);
    view! {
        <article class="project-wrap" style=format!("--i:{index}")>
            <Tilt max=5.0 class="project-tilt">
                <div
                    class="project-card"
                    role="button"
                    tabindex="0"
                    data-cursor="view"
                    aria-label=aria
                    on:click=move |_| state.project.set(Some(index))
                    on:keydown=move |ev| {
                        let key = key_of(&ev);
                        if key == "Enter" || key == " " {
                            ev.prevent_default();
                            state.project.set(Some(index));
                        }
                    }
                >
                    <div class="project-art-wrap">
                        <div class="project-art-inner">
                            <ProjectArt project=art_project/>
                        </div>
                    </div>

                    <div class="project-badge">
                        <span class="project-s">"S"</span>
                        <span>"ORIGINAL"</span>
                    </div>
                    <span class="project-year">{project.year.clone()}</span>

                    <div class="project-info">
                        <p class="project-genre">{project.genre.clone()}</p>
                        <h3 class="project-title">{project.title.clone()}</h3>
                        <p class="project-logline">{project.logline.clone()}</p>
                        <div class="project-stack">
                            {project
                                .stack
                                .clone()
                                .into_iter()
                                .map(|t| {
                                    let icon = skill_icon(&t);
                                    view! { <span class="project-chip"><Icon name=icon/>{t}</span> }
                                })
                                .collect_view()}
                        </div>
                        <div class="project-actions">
                            <span class="project-view"><Icon name="play"/>"View Project"</span>
                            {project.github.clone().map(|gh| {
                                view! {
                                    <a
                                        class="project-gh"
                                        href=gh
                                        target="_blank"
                                        rel="noreferrer"
                                        data-cursor="link"
                                        on:click=|ev| ev.stop_propagation()
                                    >
                                        <Icon name="github"/>
                                        "GitHub"
                                        <Icon name="arrow-up-right"/>
                                    </a>
                                }
                            })}
                        </div>
                    </div>
                </div>
            </Tilt>
        </article>
    }
}
