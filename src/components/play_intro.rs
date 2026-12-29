use crate::animations::{key_of, listen_window, reduced_motion, set_timeout};
use crate::app::AppState;
use crate::data::series;
use crate::icons::Icon;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

const SLIDE_MS: i32 = 3600;

/// "▶ Play Intro": darken → zoom into the portrait → full-screen highlight reel
/// built only from resume facts → fade back to the portfolio.
#[component]
pub fn PlayIntro(state: AppState) -> impl IntoView {
    let reduced = reduced_motion();
    let phase = RwSignal::new(if reduced { "reel" } else { "zoom" });
    let index = RwSignal::new(0usize);
    let paused = RwSignal::new(false);
    let slide_ref = NodeRef::<leptos::html::Div>::new();

    let close = move || state.playing.set(false);
    let next = move || {
        let i = index.get_untracked();
        let total = series().intro_slides.len();
        if i + 1 >= total {
            phase.set("end");
        } else {
            index.set(i + 1);
        }
    };
    let prev = move || {
        index.update(|i| *i = i.saturating_sub(1));
    };

    Effect::new(move |_| {
        if !reduced {
            set_timeout(1700, move || {
                if state.playing.get_untracked() && phase.get_untracked() == "zoom" {
                    phase.set("reel");
                }
            });
        }
        let guard = listen_window("keydown", move |ev| {
            match key_of(&ev).as_str() {
                "Escape" => state.playing.set(false),
                "ArrowRight" => next(),
                "ArrowLeft" => prev(),
                " " | "Spacebar" => {
                    if let Some(k) = ev.dyn_ref::<web_sys::KeyboardEvent>() {
                        k.prevent_default();
                    }
                    paused.update(|p| *p = !*p);
                }
                _ => {}
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    // Auto-close the "NOW STREAMING" end card.
    Effect::new(move |_| {
        if phase.get() == "end" {
            set_timeout(2200, move || {
                if phase.get_untracked() == "end" && state.playing.get_untracked() {
                    state.playing.set(false);
                }
            });
        }
    });

    // Reduced motion: progress bars do not animate, so auto-advance on a timer.
    Effect::new(move |_| {
        if reduced && phase.get() == "reel" && !paused.get() {
            let at = index.get();
            set_timeout(SLIDE_MS, move || {
                if phase.get_untracked() == "reel"
                    && index.get_untracked() == at
                    && !paused.get_untracked()
                {
                    next();
                }
            });
        }
    });

    // Restart the slide entrance animation whenever the slide changes.
    Effect::new(move |_| {
        let _ = index.get();
        if phase.get() == "reel" {
            if let Some(el) = slide_ref.get() {
                let _ = el.class_list().remove_1("play");
                let _ = el.offset_width();
                let _ = el.class_list().add_1("play");
            }
        }
    });

    let profile = series().profile.clone();
    let slides = series().intro_slides.clone();
    let total = slides.len();

    view! {
        <div
            class="intro-modal"
            class:is-zoom=move || phase.get() == "zoom"
            class:is-reel=move || phase.get() == "reel"
            class:is-end=move || phase.get() == "end"
            role="dialog"
            aria-modal="true"
            aria-label="Intro highlight reel"
        >
            <div class="intro-zoom" aria-hidden="true">
                <img
                    src=profile.portrait.src.clone()
                    srcset=profile.portrait.src_set.clone()
                    sizes="100vw"
                    alt=""
                    decoding="async"
                />
            </div>
            <div class="intro-vignette" aria-hidden="true"></div>

            <Show when=move || phase.get() != "zoom">
                <div class="intro-progress">
                    {(0..total)
                        .map(|i| {
                            view! {
                                <div class="intro-bar">
                                    <div
                                        class="intro-fill"
                                        class:active=move || index.get() == i && phase.get() == "reel"
                                        class:done=move || index.get() < i || phase.get() == "end"
                                        class:paused=move || paused.get()
                                        on:animationend=move |_| {
                                            if phase.get_untracked() == "reel" && !paused.get_untracked() {
                                                next();
                                            }
                                        }
                                    ></div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>

            <div class="intro-stage">
                {move || {
                    match phase.get() {
                        "reel" => {
                            let idx = index.get().min(slides.len().saturating_sub(1));
                            let slide = slides[idx].clone();
                            view! {
                                <div class="intro-slide" node_ref=slide_ref>
                                    <p class="intro-kicker">
                                        {format!("Episode {:02} · {}", idx + 1, slide.kicker)}
                                    </p>
                                    <h2 class="intro-title">{slide.title}</h2>
                                    <div class="intro-lines">
                                        {slide
                                            .lines
                                            .iter()
                                            .enumerate()
                                            .map(|(li, l)| {
                                                view! {
                                                    <p class="intro-line" style=format!("--li:{li}")>
                                                        {l.clone()}
                                                    </p>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                    {slide.chips.clone().map(|chips| {
                                        view! {
                                            <div class="intro-chips">
                                                {chips
                                                    .iter()
                                                    .enumerate()
                                                    .map(|(ci, c)| {
                                                        view! {
                                                            <span class="chip glass intro-chip" style=format!("--ci:{ci}")>
                                                                {c.clone()}
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }
                                    })}
                                </div>
                            }
                            .into_any()
                        }
                        "end" => view! {
                            <div class="intro-end">
                                <p class="intro-end-title">"NOW STREAMING"</p>
                                <p class="intro-end-name">{profile.display_name.to_uppercase()}</p>
                            </div>
                        }
                        .into_any(),
                        _ => ().into_any(),
                    }
                }}
            </div>

            <Show when=move || phase.get() == "reel">
                <button type="button" aria-label="Previous highlight" class="intro-zone intro-zone-left" on:click=move |_| prev()><Icon name="chevron-left"/></button>
                <button type="button" aria-label="Next highlight" data-cursor="play" class="intro-zone intro-zone-right" on:click=move |_| next()><Icon name="chevron-right"/></button>
            </Show>

            <div class="intro-controls">
                <div class="intro-controls-left">
                    <Show when=move || phase.get() == "reel">
                        <button
                            type="button"
                            class="intro-pause"
                            aria-label=move || if paused.get() { "Resume" } else { "Pause" }
                            on:click=move |_| paused.update(|p| *p = !*p)
                        >
                            {move || {
                                if paused.get() {
                                    view! { <Icon name="play"/> }.into_any()
                                } else {
                                    view! { <Icon name="pause"/> }.into_any()
                                }
                            }}
                        </button>
                    </Show>
                    <span class="intro-hint">"SPACE · ← → · ESC"</span>
                </div>
                <button
                    type="button"
                    class="intro-close"
                    data-cursor="close"
                    on:click=move |_| close()
                >
                    <Icon name="x"/>
                    "BACK TO BROWSE"
                </button>
            </div>
            <span class="sr-only">{total}</span>
        </div>
    }
}
