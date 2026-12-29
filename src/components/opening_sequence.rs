use crate::animations::{key_of, listen_window, reduced_motion, set_timeout};
use crate::app::{AppState, Stage};
use crate::components::fx::Magnetic;
use crate::data::series;
use crate::icons::Icon;
use leptos::prelude::*;

/// Black → studio card → SARVESH → THE SERIES → portrait reveal → role → ▶ PLAY
const TIMELINE: [(i32, u8); 6] = [
    (300, 1),
    (1900, 2),
    (2700, 3),
    (3400, 4),
    (4300, 5),
    (5000, 6),
];

#[component]
pub fn OpeningSequence(state: AppState) -> impl IntoView {
    let reduced = reduced_motion();
    let beat = RwSignal::new(if reduced { 6u8 } else { 0u8 });

    Effect::new(move |_| {
        if reduced {
            return;
        }
        for (at, b) in TIMELINE {
            set_timeout(at, move || {
                if state.stage.get_untracked() == Stage::Opening {
                    beat.set(b);
                }
            });
        }
        let guard = listen_window("keydown", move |ev| {
            let key = key_of(&ev);
            if key == "Escape" || key == "Enter" {
                if state.stage.get_untracked() == Stage::Opening {
                    state.stage.set(Stage::Profiles);
                }
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    let done = move || {
        if state.stage.get_untracked() == Stage::Opening {
            state.stage.set(Stage::Profiles);
        }
    };

    let profile = series().profile.clone();
    let tagline = profile.tagline.join("  •  ");

    view! {
        <div
            class=move || {
                let b = beat.get();
                format!(
                    "opening beat{} beat{} beat{} beat{} beat{} beat{}",
                    if b >= 1 { 1 } else { 0 },
                    if b >= 2 { 2 } else { 0 },
                    if b >= 3 { 3 } else { 0 },
                    if b >= 4 { 4 } else { 0 },
                    if b >= 5 { 5 } else { 0 },
                    if b >= 6 { 6 } else { 0 },
                )
            }
            role="dialog"
            aria-label="Opening titles"
        >
            <div class="opening-bar opening-bar-top" aria-hidden="true"></div>
            <div class="opening-bar opening-bar-bottom" aria-hidden="true"></div>
            <div class="opening-projector" aria-hidden="true"></div>

            <div class="opening-studio">
                <p class="opening-studio-text">{profile.original_label.clone()}</p>
            </div>

            <div class="opening-portrait" aria-hidden="true">
                <img
                    src=profile.portrait.src.clone()
                    srcset=profile.portrait.src_set.clone()
                    sizes="(max-width: 768px) 100vw, 900px"
                    alt=profile.portrait.alt.clone()
                    decoding="async"
                />
            </div>
            <div class="opening-vignette" aria-hidden="true"></div>

            <div class="opening-titles">
                <h1 class="opening-name">{profile.first_name.clone()}</h1>
                <p class="opening-tagline">{profile.series_tag.clone()}</p>
            </div>

            <div class="opening-bottom">
                <p class="opening-role">{tagline}</p>
                <div class="opening-play">
                    <Magnetic>
                        <button
                            type="button"
                            data-cursor="play"
                            class="btn-play"
                            prop:disabled=move || beat.get() < 6
                            on:click=move |_| done()
                        >
                            <span class="btn-play-icon"><Icon name="play"/></span>
                            " PLAY"
                        </button>
                    </Magnetic>
                </div>
            </div>

            <button type="button" class="opening-skip" on:click=move |_| done()>
                <Icon name="skip-forward"/>
                "SKIP INTRO"
            </button>
        </div>
    }
}
