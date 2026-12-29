use crate::animations::particles;
use crate::animations::{scroll, window};
use crate::app::AppState;
use crate::components::fx::Magnetic;
use crate::components::poster::SeriesMark;
use crate::data::{classic, series, WEB3FORMS_ACCESS_KEY, WEB3FORMS_ENDPOINT};
use crate::icons::{social_icon, Icon};
use gloo_net::http::Request;
use leptos::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

/// Final CTA ("TO BE CONTINUED…") plus the preserved contact section
/// (Web3Forms submission, contact cards, socials) and footer.
#[component]
pub fn FinalCta(state: AppState) -> impl IntoView {
    Effect::new(move |_| {
        let cleanup = particles::init("cta-particles", 30, "255,90,110");
        crate::animations::keep_until_cleanup(move || drop(cleanup));
    });

    let s = series();
    let profile = s.profile.clone();
    let info = classic().personal_info.clone();

    // Contact form state.
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let message = RwSignal::new(String::new());
    let submitting = RwSignal::new(false);
    let status = RwSignal::new("idle");

    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let n = name.get_untracked();
        let e = email.get_untracked();
        let m = message.get_untracked();
        if n.trim().is_empty() || e.trim().is_empty() || m.trim().is_empty() {
            status.set("empty");
            return;
        }
        submitting.set(true);
        status.set("idle");
        spawn_local(async move {
            let payload = serde_json::json!({
                "access_key": WEB3FORMS_ACCESS_KEY,
                "subject": "New portfolio message from contact form",
                "from_name": n,
                "name": n,
                "email": e,
                "message": m,
            });
            let request = match Request::post(WEB3FORMS_ENDPOINT)
                .header("Accept", "application/json")
                .json(&payload)
            {
                Ok(req) => req,
                Err(_) => {
                    submitting.set(false);
                    status.set("error");
                    return;
                }
            };
            match request.send().await {
                Ok(resp) if resp.ok() => {
                    let ok = match resp.json::<serde_json::Value>().await {
                        Ok(v) => v.get("success").and_then(|s| s.as_bool()).unwrap_or(true),
                        Err(_) => true,
                    };
                    if ok {
                        name.set(String::new());
                        email.set(String::new());
                        message.set(String::new());
                        status.set("success");
                    } else {
                        status.set("error");
                    }
                }
                _ => status.set("error"),
            }
            submitting.set(false);
        });
    };

    // Copy the real email address to the clipboard and confirm with a toast.
    let email_copy = info.email.clone();
    let copy_email = move |_| {
        let clipboard = window().navigator().clipboard();
        let promise = clipboard.write_text(&email_copy);
        spawn_local(async move {
            match JsFuture::from(promise).await {
                Ok(_) => state.toast.set(Some("Email copied to clipboard".into())),
                Err(_) => state
                    .toast
                    .set(Some("Could not copy automatically — select the address instead".into())),
            }
        });
    };

    let ctas: Vec<(String, String, bool, &'static str)> = vec![
        (
            "Let's Build".into(),
            format!("mailto:{}?subject=Let's%20build%20something", profile.email),
            true,
            "play",
        ),
        ("LinkedIn".into(), profile.links.linkedin.clone(), false, "link"),
        ("GitHub".into(), profile.links.github.clone(), false, "link"),
        ("LeetCode".into(), profile.links.leetcode.clone(), false, "link"),
        ("Instagram".into(), profile.links.instagram.clone(), false, "link"),
        ("Portfolio".into(), profile.website.clone(), false, "link"),
        ("Email".into(), format!("mailto:{}", profile.email), false, "link"),
    ];

    let year = js_sys::Date::new_0().get_full_year();
    let tel = format!("tel:{}", info.phone.replace(' ', ""));

    let socials: Vec<(String, String)> = classic()
        .social_links
        .iter()
        .map(|l| (l.label.clone(), l.href.clone()))
        .collect();

    let display_upper = profile.display_name.to_uppercase();
    let role_upper = profile.role.to_uppercase();

    view! {
        <section id="contact" class="final-cta">
            <div class="final-bg" aria-hidden="true"></div>
            <canvas id="cta-particles" class="final-particles" aria-hidden="true"></canvas>

            <p class="final-kicker reveal">"The Next Episode"</p>
            <h2 class="final-title reveal">"TO BE CONTINUED…"</h2>
            <div class="final-identity reveal">
                <p class="final-name">{display_upper}</p>
                <p class="final-role">{role_upper}</p>
            </div>

            <div class="final-links reveal">
                {ctas
                    .into_iter()
                    .map(|(label, href, primary, cursor)| {
                        let is_http = href.starts_with("http");
                        let icon = if primary { "play" } else { social_icon(&label) };
                        let text = label.to_uppercase();
                        view! {
                            <Magnetic>
                                <a
                                    class=if primary { "final-link final-link-primary" } else { "final-link" }
                                    href=href
                                    target=if is_http { "_blank" } else { "" }
                                    rel=if is_http { "noreferrer" } else { "" }
                                    data-cursor=cursor
                                >
                                    <Icon name=icon/>
                                    {text}
                                    {if !primary { Some(view! { <span class="final-link-arrow"><Icon name="arrow-up-right"/></span> }) } else { None }}
                                </a>
                            </Magnetic>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="final-actions">
                <button type="button" on:click=move |_| scroll::scroll_to_top(true)><Icon name="rotate-ccw"/>"WATCH AGAIN"</button>
                <button type="button" on:click=move |_| state.stage.set(crate::app::Stage::Opening)><Icon name="circle-play"/>"REPLAY OPENING"</button>
                <a href="/blog"><Icon name="feather"/>"READ THE BLOG"</a>
            </div>

            <div class="contact-grid gutter">
                <div class="contact-info">
                    <article class="contact-card">
                        <p class="contact-kicker">"Reach Out"</p>
                        <h3 class="contact-heading">"Open to opportunities, collaboration, and ambitious ideas."</h3>
                        <p class="contact-text">
                            "I'm always excited to talk about product ideas, engineering work, internships, and full-stack or AI-focused collaborations. If you have a project in mind, I'm happy to discuss it."
                        </p>
                    </article>

                    <div class="contact-cards">
                        <article class="contact-mini">
                            <span class="contact-mini-icon"><Icon name="mail"/></span>
                            <div>
                                <p class="contact-mini-label">"Email"</p>
                                <a href=format!("mailto:{}", info.email)>{info.email.clone()}</a>
                            </div>
                            <button
                                type="button"
                                class="copy-email"
                                aria-label="Copy email address"
                                title="Copy email address"
                                data-cursor="link"
                                on:click=copy_email
                            >
                                <Icon name="copy"/>
                            </button>
                        </article>
                        <article class="contact-mini">
                            <span class="contact-mini-icon"><Icon name="phone"/></span>
                            <div>
                                <p class="contact-mini-label">"Phone"</p>
                                <a href=tel.clone()>{info.phone.clone()}</a>
                            </div>
                        </article>
                        <article class="contact-mini">
                            <span class="contact-mini-icon"><Icon name="map-pin"/></span>
                            <div>
                                <p class="contact-mini-label">"Location"</p>
                                <p class="contact-mini-value">{info.location.clone()}</p>
                            </div>
                        </article>
                    </div>

                    <article class="contact-card contact-social-card">
                        <div class="contact-socials">
                            {socials
                                .into_iter()
                                .map(|(label, href)| {
                                    let icon = social_icon(&label);
                                    view! {
                                        <a href=href target="_blank" rel="noreferrer" data-cursor="link">
                                            <Icon name=icon/>
                                            {label}
                                        </a>
                                    }
                                })
                                .collect_view()}
                        </div>
                        <div class="contact-available">
                            <span class="contact-dot"></span>
                            "Available for new opportunities"
                        </div>
                    </article>
                </div>

                <article class="contact-card contact-form-card">
                    <div class="contact-form-head">
                        <p class="contact-kicker">"Send A Message"</p>
                        <h3 class="contact-heading">"Start the conversation here."</h3>
                        <p class="contact-text">"Messages from this form are delivered directly to my Gmail inbox."</p>
                        {move || {
                            let st = status.get();
                            if st == "success" {
                                Some(view! {
                                    <p class="contact-status success">
                                        "Message sent successfully. Your name, email, and message were cleared after delivery."
                                    </p>
                                })
                            } else if st == "error" {
                                Some(view! {
                                    <p class="contact-status error">
                                        "Failed to send message. Please try again or contact me directly via email."
                                    </p>
                                })
                            } else if st == "empty" {
                                Some(view! {
                                    <p class="contact-status error">"Please fill in your name, email, and message."</p>
                                })
                            } else {
                                None
                            }
                        }}
                    </div>

                    <form class="contact-form" autocomplete="off" on:submit=submit>
                        <div class="form-field">
                            <label for="contact-name"><Icon name="user"/>"Full Name"</label>
                            <input
                                id="contact-name"
                                name="name"
                                type="text"
                                placeholder="Enter your full name"
                                required=true
                                prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-field">
                            <label for="contact-email"><Icon name="mail"/>"Email Address"</label>
                            <input
                                id="contact-email"
                                name="email"
                                type="email"
                                placeholder="your.email@example.com"
                                required=true
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-field">
                            <label for="contact-message"><Icon name="message-square"/>"Message"</label>
                            <textarea
                                id="contact-message"
                                name="message"
                                rows="6"
                                placeholder="Tell me about your project, opportunity, or idea..."
                                required=true
                                prop:value=move || message.get()
                                on:input=move |ev| message.set(event_target_value(&ev))
                            ></textarea>
                        </div>
                        <button
                            type="submit"
                            class="contact-submit"
                            class:loading=move || submitting.get()
                            prop:disabled=move || submitting.get()
                            aria-busy=move || if submitting.get() { "true" } else { "false" }
                        >
                            <Icon name="send"/>
                            {move || if submitting.get() { "Sending..." } else { "Send Message" }}
                        </button>
                        <p class="contact-form-note">"I'll try to reply within 48 hours."</p>
                    </form>
                </article>
            </div>

            <footer class="final-footer">
                <div class="final-footer-mark">
                    <SeriesMark/>
                </div>
                <p class="final-footer-text">
                    {format!(
                        "© {year} {}. A personal, streaming-inspired portfolio — not affiliated with any streaming service.",
                        profile.display_name
                    )}
                </p>
            </footer>
        </section>
    }
}
