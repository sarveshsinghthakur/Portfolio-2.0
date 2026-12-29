//! Command palette (Ctrl/Cmd + K): search, keyboard navigation, Enter to run,
//! Escape to close. Commands navigate to sections, open the resume, open the
//! blog, or open external profiles — all using the original data.

use crate::animations::{by_id, key_of, listen_window, reduced_motion, scroll, set_timeout, window};
use crate::app::{AppState, Stage};
use crate::data::series;
use crate::icons::{social_icon, Icon};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CmdKind {
    Section,
    Route,
    Resume,
    External,
}

#[derive(Clone)]
struct Cmd {
    label: String,
    group: &'static str,
    icon: &'static str,
    kind: CmdKind,
    target: String,
}

fn build_commands() -> Vec<Cmd> {
    let p = &series().profile;
    let section = |label: &str, group: &'static str, icon: &'static str, id: &str| Cmd {
        label: label.to_string(),
        group,
        icon,
        kind: CmdKind::Section,
        target: id.to_string(),
    };
    vec![
        section("Home", "Navigate", "house", "top"),
        section("About", "Navigate", "user-round", "about"),
        section("Experience", "Navigate", "briefcase-business", "journey"),
        section("Education", "Navigate", "graduation-cap", "story"),
        section("Skills", "Navigate", "cpu", "skills"),
        section("Projects", "Navigate", "film", "originals"),
        section("Certificates", "Navigate", "badge-check", "moments"),
        section("Achievements", "Navigate", "trophy", "moments"),
        section("LeetCode", "Navigate", "code-xml", "leetcode"),
        Cmd {
            label: "Resume".into(),
            group: "Action",
            icon: "file-text",
            kind: CmdKind::Resume,
            target: String::new(),
        },
        Cmd {
            label: "Contact".into(),
            group: "Navigate",
            icon: "send",
            kind: CmdKind::Section,
            target: "contact".into(),
        },
        Cmd {
            label: "Blog".into(),
            group: "Page",
            icon: "newspaper",
            kind: CmdKind::Route,
            target: "/blog".into(),
        },
        Cmd {
            label: "GitHub".into(),
            group: "Profile",
            icon: social_icon("GitHub"),
            kind: CmdKind::External,
            target: p.links.github.clone(),
        },
        Cmd {
            label: "LinkedIn".into(),
            group: "Profile",
            icon: social_icon("LinkedIn"),
            kind: CmdKind::External,
            target: p.links.linkedin.clone(),
        },
    ]
}

fn filter(commands: &[Cmd], query: &str) -> Vec<Cmd> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return commands.to_vec();
    }
    commands
        .iter()
        .filter(|c| {
            c.label.to_lowercase().contains(&q)
                || c.group.to_lowercase().contains(&q)
                || c.target.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

fn on_home_route() -> bool {
    let path = window().location().pathname().unwrap_or_else(|_| "/".into());
    let trimmed = path.trim_end_matches('/');
    trimmed.is_empty() || trimmed == "/index.html"
}

fn run_command(state: AppState, kind: CmdKind, target: String) {
    state.palette.set(false);
    match kind {
        CmdKind::Section => {
            let is_top = target == "top";
            let offset = if is_top { 0.0 } else { -64.0 };
            if on_home_route() {
                if state.stage.get_untracked() != Stage::Home {
                    state.stage.set(Stage::Home);
                }
                let id = target.clone();
                set_timeout(120, move || scroll::scroll_to_id(&id, offset, true));
            } else if by_id(&target).is_some() {
                scroll::scroll_to_id(&target, offset, true);
            } else {
                let _ = window().location().set_href(&format!("/#{}", target));
            }
        }
        CmdKind::Route => {
            let _ = window().location().set_href(&target);
        }
        CmdKind::Resume => {
            state.resume_open.set(true);
        }
        CmdKind::External => {
            if !target.is_empty() {
                let _ = window().open_with_url_and_target(&target, "_blank");
            }
        }
    }
}

#[component]
pub fn CommandPalette(state: AppState) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(0usize);
    let input_ref = NodeRef::<html::Input>::new();

    Effect::new(move |_| {
        let guard = listen_window("keydown", move |ev| {
            let kb = ev.dyn_ref::<web_sys::KeyboardEvent>();
            let (ctrl, meta) = kb
                .map(|k| (k.ctrl_key(), k.meta_key()))
                .unwrap_or((false, false));
            let key = key_of(&ev);
            if (ctrl || meta) && key.eq_ignore_ascii_case("k") {
                ev.prevent_default();
                let next = !state.palette.get_untracked();
                state.palette.set(next);
                return;
            }
            if !state.palette.get_untracked() {
                return;
            }
            match key.as_str() {
                "Escape" => {
                    ev.prevent_default();
                    state.palette.set(false);
                }
                "ArrowDown" => {
                    ev.prevent_default();
                    let len = filter(&build_commands(), &query.get_untracked()).len();
                    if len > 0 {
                        selected.update(|s| *s = (*s + 1) % len);
                    }
                }
                "ArrowUp" => {
                    ev.prevent_default();
                    let len = filter(&build_commands(), &query.get_untracked()).len();
                    if len > 0 {
                        selected.update(|s| *s = (*s + len - 1) % len);
                    }
                }
                "Enter" => {
                    ev.prevent_default();
                    let items = filter(&build_commands(), &query.get_untracked());
                    if let Some(cmd) = items.get(selected.get_untracked().min(items.len().saturating_sub(1))) {
                        run_command(state, cmd.kind, cmd.target.clone());
                    }
                }
                _ => {}
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    // Focus the input and reset search each time the palette opens.
    Effect::new(move |_| {
        if state.palette.get() {
            query.set(String::new());
            selected.set(0);
            set_timeout(40, move || {
                if let Some(input) = input_ref.get() {
                    let _ = input.focus();
                }
            });
        }
    });

    let filtered = move || {
        let items = filter(&build_commands(), &query.get());
        if items.is_empty() {
            return view! {
                <p class="cmd-empty">"No commands match your search."</p>
            }
            .into_any();
        }
        let active = selected.get().min(items.len().saturating_sub(1));
        items
            .into_iter()
            .enumerate()
            .map(|(i, cmd)| {
                let current = i == active;
                let click_kind = cmd.kind;
                let click_target = cmd.target.clone();
                let target_attr = cmd.target.clone();
                view! {
                    <button
                        type="button"
                        role="option"
                        class="cmd-item"
                        class:active=current
                        aria-selected=if current { "true" } else { "false" }
                        data-cmd-target=target_attr
                        on:pointerenter=move |_| selected.set(i)
                        on:click=move |_| run_command(state, click_kind, click_target.clone())
                    >
                        <span class="cmd-item-icon"><Icon name=cmd.icon/></span>
                        <span class="cmd-item-label">{cmd.label.clone()}</span>
                        <span class="cmd-item-group">{cmd.group}</span>
                        <span class="cmd-item-arrow"><Icon name="arrow-right"/></span>
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };

    view! {
        <Show when=move || state.palette.get()>
            <div class="cmd-overlay" role="dialog" aria-modal="true" aria-label="Command palette">
                <div class="cmd-backdrop" on:click=move |_| state.palette.set(false)></div>
                <div class="cmd-panel">
                    <div class="cmd-input-row">
                        <span class="cmd-search-icon"><Icon name="search"/></span>
                        <input
                            id="cmd-input"
                            node_ref=input_ref
                            class="cmd-input"
                            type="text"
                            role="combobox"
                            aria-expanded="true"
                            aria-controls="cmd-list"
                            aria-autocomplete="list"
                            placeholder="Search sections and actions..."
                            autocomplete="off"
                            spellcheck="false"
                            prop:value=move || query.get()
                            on:input=move |ev| {
                                query.set(event_target_value(&ev));
                                selected.set(0);
                            }
                        />
                        <kbd class="cmd-kbd">ESC</kbd>
                    </div>
                    <div id="cmd-list" class="cmd-list" role="listbox" aria-label="Commands">
                        {filtered}
                    </div>
                    <div class="cmd-foot">
                        <span><kbd>{"↑"}</kbd><kbd>{"↓"}</kbd>" navigate"</span>
                        <span><kbd>{"↵"}</kbd>" select"</span>
                        <span><kbd>esc</kbd>" close"</span>
                        {(!reduced_motion()).then(|| view! { <span class="cmd-foot-brand">"Portfolio 2.0"</span> })}
                    </div>
                </div>
            </div>
        </Show>
    }
}
