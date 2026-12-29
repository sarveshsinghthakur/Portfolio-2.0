use crate::animations::scroll;
use crate::animations::transitions::init_active_section;
use crate::animations::{add_listener, document, listen_window, window};
use crate::app::{pick_profile, AppState};
use crate::components::poster::SeriesMark;
use crate::components::profile_selector::ProfileAvatar;
use crate::data::{profile_links, section_meta, series, viewer_profile};
use crate::icons::{section_icon, social_icon, Icon};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use std::cell::Cell;
use std::rc::Rc;

#[component]
pub fn Navbar(state: AppState) -> impl IntoView {
    let solid = RwSignal::new(false);
    let hidden = RwSignal::new(false);
    let menu = RwSignal::new(false);
    let mobile_nav = RwSignal::new(false);
    let active = RwSignal::new("top".to_string());
    let menu_ref = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        let prev = Rc::new(Cell::new(0.0));
        let guard = listen_window("scroll", move |_| {
            let y = window().scroll_y().unwrap_or(0.0);
            solid.set(y > 40.0);
            hidden.set(
                y > 400.0
                    && y > prev.get()
                    && !menu.get_untracked()
                    && !mobile_nav.get_untracked(),
            );
            prev.set(y);
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    // Close the profile menu on outside pointerdown.
    Effect::new(move |_| {
        if !menu.get() {
            return;
        }
        let menu_el = menu_ref.get();
        let target: web_sys::EventTarget = document().unchecked_into();
        let guard = add_listener(&target, "pointerdown", move |ev| {
            let inside = match (&menu_el, ev.target()) {
                (Some(m), Some(t)) => t
                    .dyn_ref::<web_sys::Node>()
                    .map(|n| m.contains(Some(n)))
                    .unwrap_or(false),
                _ => false,
            };
            if !inside {
                menu.set(false);
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    // Active section tracking.
    Effect::new(move |_| {
        let order = viewer_profile(&state.profile_id.get()).order.clone();
        let mut ids = vec!["top".to_string()];
        ids.extend(order);
        ids.push("leetcode".to_string());
        let active_set = active;
        let cleanup = init_active_section(ids, move |id| active_set.set(id));
        crate::animations::keep_until_cleanup(move || drop(cleanup));
    });

    let go = move |id: &str| {
        mobile_nav.set(false);
        let offset = if id == "top" { 0.0 } else { -64.0 };
        scroll::scroll_to_id(id, offset, true);
    };

    let links = profile_links();

    view! {
        <header class="nav-header" class:solid=move || solid.get() || mobile_nav.get() class:hidden=move || hidden.get() && !menu.get() && !mobile_nav.get()>
            <div class="nav-inner gutter">
                <div class="nav-left">
                    <button type="button" class="nav-brand" aria-label="Back to top" on:click=move |_| go("top")>
                        <SeriesMark/>
                    </button>
                    <nav class="nav-links" aria-label="Sections">
                        <button
                            type="button"
                            class="nav-link"
                            class:active=move || active.get() == "top"
                            on:click=move |_| go("top")
                        >
                            <Icon name="house"/>
                            "Home"
                        </button>
                        {move || {
                            viewer_profile(&state.profile_id.get())
                                .order
                                .iter()
                                .map(|id| {
                                    let id = id.clone();
                                    let label = section_meta(&id).map(|m| m.nav.clone()).unwrap_or_default();
                                    let icon = section_icon(&id);
                                    let id_click = id.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="nav-link"
                                            class:active=move || active.get() == id
                                            on:click=move |_| go(&id_click)
                                        >
                                            <Icon name=icon/>
                                            {label}
                                        </button>
                                    }
                                })
                                .collect_view()
                        }}
                        <button
                            type="button"
                            class="nav-link"
                            class:active=move || active.get() == "leetcode"
                            on:click=move |_| go("leetcode")
                        >
                            <Icon name="code-xml"/>
                            "LeetCode"
                        </button>
                        <a class="nav-link" href="/blog"><Icon name="newspaper"/>"Blog"</a>
                    </nav>
                </div>

                <div class="nav-right">
                    <div class="nav-socials">
                        {links
                            .iter()
                            .map(|(label, href, _text)| {
                                let is_http = href.starts_with("http");
                                let icon = social_icon(label);
                                view! {
                                    <a
                                        class="nav-social"
                                        href=href.clone()
                                        target=if is_http { "_blank" } else { "" }
                                        rel=if is_http { "noreferrer" } else { "" }
                                        aria-label=label.clone()
                                        title=label.clone()
                                        data-cursor="link"
                                    >
                                        <Icon name=icon/>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                    <button
                        type="button"
                        class="nav-cmd"
                        aria-label="Open command palette"
                        title="Search (Ctrl+K)"
                        on:click=move |_| state.palette.set(true)
                    >
                        <Icon name="search"/>
                        <span class="nav-cmd-kbd">"⌘K"</span>
                    </button>
                    <button type="button" class="nav-build" on:click=move |_| go("contact")>
                        <Icon name="send"/>
                        "LET'S BUILD"
                    </button>
                    <div class="nav-profile" node_ref=menu_ref>
                        <button
                            type="button"
                            class="nav-profile-btn"
                            aria-haspopup="menu"
                            aria-expanded=move || if menu.get() { "true" } else { "false" }
                            aria-label=move || {
                                format!("Viewing as {}. Switch profile", viewer_profile(&state.profile_id.get()).name)
                            }
                            on:click=move |_| menu.update(|m| *m = !*m)
                        >
                            {move || view! { <ProfileAvatar id=state.profile_id.get() small=true/> }}
                            <span class="nav-caret" class:open=move || menu.get()><Icon name="chevron-down"/></span>
                        </button>
                        <Show when=move || menu.get()>
                            <div role="menu" class="profile-menu">
                                <p class="profile-menu-title">"WHO'S WATCHING?"</p>
                                {series()
                                    .viewer_profiles
                                    .iter()
                                    .map(|p| {
                                        let pid = p.id.clone();
                                        let pid_click = p.id.clone();
                                        let pid_check = p.id.clone();
                                        view! {
                                            <button
                                                role="menuitem"
                                                type="button"
                                                class="profile-menu-item"
                                                class:selected=move || state.profile_id.get() == pid_check
                                                on:click=move |_| {
                                                    pick_profile(state, pid_click.clone());
                                                    menu.set(false);
                                                }
                                            >
                                                <ProfileAvatar id=pid small=true/>
                                                <span>
                                                    <span class="profile-menu-name">{p.name.clone()}</span>
                                                    <span class="profile-menu-blurb">{p.blurb.clone()}</span>
                                                </span>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </Show>
                    </div>
                    <button
                        type="button"
                        class="nav-burger"
                        class:open=move || mobile_nav.get()
                        aria-label=move || if mobile_nav.get() { "Close menu" } else { "Open menu" }
                        aria-expanded=move || if mobile_nav.get() { "true" } else { "false" }
                        on:click=move |_| {
                            hidden.set(false);
                            mobile_nav.update(|v| *v = !*v);
                        }
                    >
                        <span></span>
                        <span></span>
                    </button>
                </div>
            </div>

            <Show when=move || mobile_nav.get()>
                <nav aria-label="Sections" class="mobile-nav gutter">
                    <button
                        type="button"
                        class="mobile-nav-link"
                        class:active=move || active.get() == "top"
                        on:click=move |_| go("top")
                    >
                        <Icon name="house"/>
                        "Home"
                    </button>
                    {move || {
                        viewer_profile(&state.profile_id.get())
                            .order
                            .iter()
                            .map(|id| {
                                let id = id.clone();
                                let label = section_meta(&id).map(|m| m.nav.clone()).unwrap_or_default();
                                let icon = section_icon(&id);
                                let id_click = id.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="mobile-nav-link"
                                        class:active=move || active.get() == id
                                        on:click=move |_| go(&id_click)
                                    >
                                        <Icon name=icon/>
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                    <button
                        type="button"
                        class="mobile-nav-link"
                        class:active=move || active.get() == "leetcode"
                        on:click=move |_| go("leetcode")
                    >
                        <Icon name="code-xml"/>
                        "LeetCode"
                    </button>
                    <a class="mobile-nav-link" href="/blog"><Icon name="newspaper"/>"Blog"</a>
                    <button type="button" class="mobile-nav-link" on:click=move |_| go("contact")>
                        <Icon name="send"/>
                        "Let's Build"
                    </button>
                    <button
                        type="button"
                        class="mobile-nav-link"
                        on:click=move |_| {
                            mobile_nav.set(false);
                            state.palette.set(true);
                        }
                    >
                        <Icon name="search"/>
                        "Search"
                    </button>
                    <div class="mobile-nav-socials">
                        {links
                            .iter()
                            .map(|(label, href, _)| {
                                let is_http = href.starts_with("http");
                                let icon = social_icon(label);
                                view! {
                                    <a
                                        class="mobile-social"
                                        href=href.clone()
                                        target=if is_http { "_blank" } else { "" }
                                        rel=if is_http { "noreferrer" } else { "" }
                                    >
                                        <Icon name=icon/>
                                        {label.to_uppercase()}
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                </nav>
            </Show>
        </header>
    }
}
