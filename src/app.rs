use crate::animations::{cursor, parallax, scroll, set_timeout, transitions, window};
use crate::components::command_palette::CommandPalette;
use crate::components::opening_sequence::OpeningSequence;
use crate::components::play_intro::PlayIntro;
use crate::components::profile_selector::ProfileSelector;
use crate::components::project_modal::ProjectModal;
use crate::components::resume_modal::ResumeModal;
use crate::data::{series, viewer_profile, PROFILE_STORAGE_KEY};
use crate::icons::Icon;
use crate::pages::{blog::Blog, home::Home, not_found::NotFound};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Opening,
    Profiles,
    Home,
}

/// Shared application state. Every field is a copyable signal, so components
/// receive the whole state without callback plumbing.
#[derive(Clone, Copy)]
pub struct AppState {
    pub stage: RwSignal<Stage>,
    pub profile_id: RwSignal<String>,
    pub playing: RwSignal<bool>,
    pub project: RwSignal<Option<usize>>,
    pub resume_open: RwSignal<bool>,
    pub palette: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        let stored = read_stored_profile();
        let initial_stage = if stored.is_some() { Stage::Home } else { Stage::Opening };
        let initial_profile = stored.unwrap_or_else(|| "sarvesh".to_string());
        AppState {
            stage: RwSignal::new(initial_stage),
            profile_id: RwSignal::new(initial_profile),
            playing: RwSignal::new(false),
            project: RwSignal::new(None),
            resume_open: RwSignal::new(false),
            palette: RwSignal::new(false),
            toast: RwSignal::new(None),
        }
    }
}

fn read_stored_profile() -> Option<String> {
    let storage = window().session_storage().ok().flatten()?;
    let value = storage.get_item(PROFILE_STORAGE_KEY).ok().flatten()?;
    if series().viewer_profiles.iter().any(|p| p.id == value) {
        Some(value)
    } else {
        None
    }
}

fn store_profile(id: &str) {
    if let Ok(Some(storage)) = window().session_storage() {
        let _ = storage.set_item(PROFILE_STORAGE_KEY, id);
    }
}

/// Profile switching with session persistence. On the home page it shows a
/// toast and scrolls to the top; on the opening/profile screens it enters home.
pub fn pick_profile(state: AppState, id: String) {
    state.profile_id.set(id.clone());
    store_profile(&id);
    if state.stage.get_untracked() != Stage::Home {
        scroll::scroll_to_top(false);
        state.stage.set(Stage::Home);
    } else {
        let p = viewer_profile(&id);
        state
            .toast
            .set(Some(format!("Now watching as {} — {}", p.name, p.blurb.to_lowercase())));
        scroll::scroll_to_top(true);
    }
}

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::new();

    // Global pointer + scroll effects are installed once and cleaned up on unmount.
    Effect::new(move |_| {
        let cursor_cleanup = cursor::init();
        let parallax_cleanup = parallax::init();
        let progress_cleanup = transitions::init_scroll_progress();
        crate::animations::keep_until_cleanup(move || {
            drop(cursor_cleanup);
            drop(parallax_cleanup);
            drop(progress_cleanup);
        });
    });

    // Lock page scroll while any overlay (project modal, resume modal, intro
    // reel) is open. Reading the signals here keeps the lock in sync with the
    // rendered overlays without relying on unmount cleanup order.
    Effect::new(move |_| {
        let locked = state.project.get().is_some()
            || state.resume_open.get()
            || state.playing.get()
            || state.palette.get();
        scroll::set_scroll_locked(locked);
    });

    // Toast auto-dismiss.
    Effect::new(move |_| {
        if let Some(msg) = state.toast.get() {
            set_timeout(3200, move || {
                if state.toast.get_untracked().as_deref() == Some(msg.as_str()) {
                    state.toast.set(None);
                }
            });
        }
    });

    let path = window()
        .location()
        .pathname()
        .unwrap_or_else(|_| "/".to_string());
    let normalized = path.trim_end_matches('/');
    let route = match normalized {
        "" | "/index.html" => "home",
        "/blog" => "blog",
        _ => "notfound",
    };

    view! {
        <div class="app">
            <div class="grain" aria-hidden="true"></div>
            <div id="scroll-progress" class="scroll-progress" aria-hidden="true">
                <span id="scroll-progress-bar" class="scroll-progress-bar"></span>
            </div>
            <div id="cursor" class="cursor" aria-hidden="true">
                <span id="cursor-label" class="cursor-label"></span>
            </div>
            <div id="cursor-ring" class="cursor-ring" aria-hidden="true"></div>

            <div class="page-enter">
            {match route {
                "home" => view! { <HomeRoute state=state/> }.into_any(),
                "blog" => view! { <Blog/> }.into_any(),
                _ => view! { <NotFound/> }.into_any(),
            }}
            </div>

            <button
                id="to-top"
                type="button"
                class="to-top"
                aria-label="Back to top"
                title="Back to top"
                data-cursor="link"
                on:click=move |_| scroll::scroll_to_top(true)
            >
                <Icon name="arrow-up"/>
            </button>

            <CommandPalette state=state/>

            {move || {
                if state.playing.get() {
                    Some(view! { <PlayIntro state=state/> })
                } else {
                    None
                }
            }}
            {move || {
                state
                    .project
                    .get()
                    .map(|idx| view! { <ProjectModal state=state index=idx/> })
            }}
            {move || {
                if state.resume_open.get() {
                    Some(view! { <ResumeModal state=state/> })
                } else {
                    None
                }
            }}

            {move || {
                state
                    .toast
                    .get()
                    .map(|msg| view! { <div role="status" class="toast glass">{msg}</div> })
            }}
        </div>
    }
}

#[component]
fn HomeRoute(state: AppState) -> impl IntoView {
    view! {
        {move || match state.stage.get() {
            Stage::Opening => view! { <OpeningSequence state=state/> }.into_any(),
            Stage::Profiles => view! { <ProfileSelector state=state/> }.into_any(),
            Stage::Home => view! { <Home state=state/> }.into_any(),
        }}
    }
}
