use crate::animations::{key_of, listen_window};
use crate::app::{pick_profile, AppState};
use crate::data::{series, viewer_profile};
use crate::icons::Icon;
use leptos::prelude::*;

/// Avatar for a viewer profile: the portrait for Sarvesh, a glyph tile for others.
#[component]
pub fn ProfileAvatar(id: String, #[prop(optional)] small: bool) -> impl IntoView {
    let box_class = if small { "avatar avatar-sm" } else { "avatar avatar-lg" };
    if id == "sarvesh" {
        view! {
            <span class=format!("{box_class} avatar-photo")>
                <img src="/assets/me.jpeg" alt="" loading="lazy" decoding="async" />
            </span>
        }
        .into_any()
    } else {
        let color = viewer_profile(&id).color.clone();
        let icon = match id.as_str() {
            "recruiter" => "briefcase-business",
            "developer" => "code-xml",
            _ => "sparkles",
        };
        view! {
            <span
                class=format!("{box_class} avatar-glyph")
                style=format!("background:linear-gradient(145deg, {color}, #0b0b10 120%)")
            >
                <Icon name=icon/>
            </span>
        }
        .into_any()
    }
}

#[component]
pub fn ProfileSelector(state: AppState) -> impl IntoView {
    Effect::new(move |_| {
        let guard = listen_window("keydown", move |ev| {
            if key_of(&ev) == "Escape" {
                pick_profile(state, "sarvesh".to_string());
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    view! {
        <div class="profile-select" role="dialog" aria-label="Who's watching?">
            <div class="profile-select-glow" aria-hidden="true"></div>
            <h2 class="profile-select-title"><Icon name="users"/>"Who's watching?"</h2>
            <ul class="profile-grid">
                {series()
                    .viewer_profiles
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let pid = p.id.clone();
                        let pid_click = p.id.clone();
                        let is_main = p.id == "sarvesh";
                        view! {
                            <li class="profile-item" style=format!("--i:{i}")>
                                <button
                                    type="button"
                                    class="profile-choice"
                                    data-cursor="play"
                                    on:click=move |_| pick_profile(state, pid_click.clone())
                                >
                                    <span class="profile-avatar-ring">
                                        <ProfileAvatar id=pid/>
                                        {if is_main {
                                            Some(view! { <span class="profile-main-badge"><Icon name="star"/>"MAIN"</span> })
                                        } else {
                                            None
                                        }}
                                    </span>
                                    <span class="profile-choice-name">{p.name.clone()}</span>
                                    <span class="profile-choice-blurb">{p.blurb.clone()}</span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <p class="profile-select-note">
                "Every profile watches the same true story of "
                {series().profile.display_name.clone()}
                " — it only changes what plays first."
            </p>
        </div>
    }
}
