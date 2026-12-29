use crate::animations::scroll;
use crate::components::poster::SeriesMark;
use crate::data::classic;
use crate::icons::{social_icon, Icon};
use leptos::prelude::*;

/// Footer used on the blog page. Keeps the original footer content (name,
/// summary, social links, copyright, back to top).
#[component]
pub fn SiteFooter() -> impl IntoView {
    let info = classic().personal_info.clone();
    let socials = classic().social_links.clone();
    let year = js_sys::Date::new_0().get_full_year();

    view! {
        <footer class="site-footer">
            <div class="site-footer-top">
                <div>
                    <p class="site-footer-name">{info.name.clone()}</p>
                    <p class="site-footer-text">
                        "Full-stack developer, data science enthusiast, and software engineer focused on building useful digital products with strong visual identity."
                    </p>
                </div>
                <div class="site-footer-socials">
                    {socials
                        .into_iter()
                        .map(|s| {
                            let icon = social_icon(&s.label);
                            view! {
                                <a href=s.href target="_blank" rel="noreferrer" data-cursor="link">
                                    <Icon name=icon/>
                                    {s.label}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="site-footer-bottom">
                <p>"All rights reserved © "{year}</p>
                <div class="site-footer-bottom-actions">
                    <a href="/" data-cursor="link">
                        <SeriesMark/>
                    </a>
                    <button type="button" on:click=move |_| scroll::scroll_to_top(true)><Icon name="arrow-up"/>"Back to Top"</button>
                </div>
            </div>
        </footer>
    }
}
