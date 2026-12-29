use crate::components::fx::SectionHeading;
use crate::data::{leetcode, series};
use crate::icons::{social_icon, Icon};
use leptos::prelude::*;

/// LeetCode profile presented as a cinematic section. Uses the live snapshot in
/// `src/data/leetcode.json` (hourly updater) with the classic snapshot fallback.
#[component]
pub fn LeetCode() -> impl IntoView {
    let lc = leetcode();
    let profile_link = series().profile.links.leetcode.clone();

    let max_lang = lc.languages.iter().map(|l| l.solved).max().unwrap_or(1).max(1) as f64;
    let ratio = ((lc.solved as f64 / lc.total_submissions.max(1) as f64) * 360.0).clamp(32.0, 360.0);
    let ring_style = format!(
        "background: conic-gradient(#e5132b 0deg {ratio:.1}deg, rgba(255,255,255,0.08) {ratio:.1}deg 360deg)"
    );
    let focus_tags = lc.focus_tags.clone().unwrap_or_default();

    view! {
        <SectionHeading
            kicker="Competitive Programming"
            title="LeetCode"
            icon="code-xml"
            aside="Public profile snapshot of my algorithmic problem solving — refreshed hourly from the LeetCode API."
        />

        <div class="lc-grid gutter">
            <article class="lc-card lc-profile reveal">
                <div class="lc-profile-top">
                    <img class="lc-avatar" src=lc.avatar.clone() alt=lc.name.clone() loading="lazy" decoding="async"/>
                    <div>
                        <h3 class="lc-name">{lc.name.clone()}</h3>
                        <p class="lc-handle">{format!("@{}", lc.username)}</p>
                        <p class="lc-rank">{format!("Rank {}", lc.ranking)}</p>
                        <p class="lc-about">{lc.about.clone()}</p>
                    </div>
                </div>

                <div class="lc-facts">
                    <div class="lc-fact">
                        <span class="lc-fact-label"><Icon name="map-pin"/>"Location"</span>
                        <span class="lc-fact-value">{lc.country.clone()}</span>
                    </div>
                    <div class="lc-fact">
                        <span class="lc-fact-label"><Icon name="graduation-cap"/>"School"</span>
                        <span class="lc-fact-value">{lc.school.clone()}</span>
                    </div>
                </div>

                <div class="lc-tags">
                    {focus_tags
                        .into_iter()
                        .map(|t| view! { <span class="lc-tag"><Icon name="tag"/>{t}</span> })
                        .collect_view()}
                </div>

                <div class="lc-cta">
                    <a class="btn btn-crimson" href=profile_link target="_blank" rel="noreferrer" data-cursor="link">
                        <Icon name=social_icon("LeetCode")/>
                        "Open LeetCode Profile"
                        <Icon name="arrow-up-right"/>
                    </a>
                </div>
            </article>

            <div class="lc-column">
                <div class="lc-row lc-row-top">
                    <article class="lc-card lc-ring-card reveal">
                        <div class="lc-ring-wrap">
                            <div class="lc-ring" style=ring_style>
                                <div class="lc-ring-inner"></div>
                                <div class="lc-ring-text">
                                    <p class="lc-ring-value" data-count=lc.solved>{lc.solved}</p>
                                    <p class="lc-ring-label">"Solved"</p>
                                </div>
                            </div>
                            <p class="lc-ring-note">
                                {format!(
                                    "{} total accepted submissions from the public profile snapshot.",
                                    lc.total_submissions
                                )}
                            </p>
                        </div>
                    </article>

                    <article class="lc-diffs reveal">
                        <div class="lc-diff">
                            <p class="lc-diff-label">"Easy"</p>
                            <p class="lc-diff-value lc-easy" data-count=lc.easy>{lc.easy}</p>
                        </div>
                        <div class="lc-diff">
                            <p class="lc-diff-label">"Medium"</p>
                            <p class="lc-diff-value lc-medium" data-count=lc.medium>{lc.medium}</p>
                        </div>
                        <div class="lc-diff">
                            <p class="lc-diff-label">"Hard"</p>
                            <p class="lc-diff-value lc-hard" data-count=lc.hard>{lc.hard}</p>
                        </div>
                    </article>
                </div>

                <div class="lc-row">
                    <article class="lc-card reveal">
                        <div class="lc-card-head">
                            <span class="lc-icon"><Icon name="badge-check"/></span>
                            <div>
                                <p class="lc-card-kicker">"Badges"</p>
                                <p class="lc-card-title" data-count=lc.total_badges>{lc.total_badges}</p>
                            </div>
                        </div>
                        <div class="lc-badge-box">
                            <p class="lc-card-kicker">"Most Recent Badge"</p>
                            <p class="lc-badge-name">{lc.current_badge.clone()}</p>
                        </div>
                        <p class="lc-sync">{lc.last_synced_label.clone()}</p>
                    </article>

                    <article class="lc-card reveal">
                        <div class="lc-card-head">
                            <span class="lc-icon"><Icon name="code-xml"/></span>
                            <div>
                                <p class="lc-card-kicker">"Top Languages"</p>
                                <p class="lc-card-sub">"Most solved by language"</p>
                            </div>
                        </div>
                        <div class="lc-langs">
                            {lc.languages
                                .iter()
                                .map(|l| {
                                    let pct = ((l.solved as f64 / max_lang) * 100.0).min(100.0);
                                    view! {
                                        <div class="lc-lang">
                                            <div class="lc-lang-row">
                                                <span>{l.name.clone()}</span>
                                                <span>{l.solved}</span>
                                            </div>
                                            <div class="lc-bar">
                                                <div class="lc-bar-fill" style=format!("width:{pct:.1}%")></div>
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </article>
                </div>

                <article class="lc-card reveal">
                    <div class="lc-card-head">
                        <span class="lc-icon"><Icon name="chart-column"/></span>
                        <div>
                            <p class="lc-card-kicker">"Strong Topics"</p>
                            <p class="lc-card-sub">"Problem categories solved the most"</p>
                        </div>
                    </div>
                    <div class="lc-topics">
                        {lc.strong_topics
                            .iter()
                            .map(|t| {
                                view! {
                                    <div class="lc-topic">
                                        <p class="lc-topic-name">{t.name.clone()}</p>
                                        <p class="lc-topic-value">{t.solved}</p>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </article>
            </div>
        </div>
    }
}
