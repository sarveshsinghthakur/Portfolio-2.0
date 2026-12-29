use crate::components::fx::{RailButtons, SectionHeading, Tilt};
use crate::components::poster::PosterBackdrop;
use crate::data::{series, Episode};
use crate::icons::Icon;
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn Seasons() -> impl IntoView {
    let s = series();
    let seasons = &s.seasons;
    let default_active = if seasons.len() >= 2 { seasons.len() - 2 } else { 0 };
    let active = RwSignal::new(default_active);
    let rail = NodeRef::<html::Div>::new();

    let tabs = seasons
        .iter()
        .enumerate()
        .map(|(i, season)| {
            let number = season.number;
            let title = season.title.clone();
            view! {
                <button
                    type="button"
                    role="tab"
                    class="season-tab"
                    class:active=move || active.get() == i
                    aria-selected=move || if active.get() == i { "true" } else { "false" }
                    on:click=move |_| {
                        active.set(i);
                        if let Some(el) = rail.get() {
                            el.set_scroll_left(0);
                        }
                    }
                >
                    <span class="season-tab-kicker">{format!("SEASON {number:02}")}</span>
                    <span class="season-tab-name">{title}</span>
                </button>
            }
        })
        .collect_view();

    view! {
        <SectionHeading
            kicker=format!("{} Seasons", seasons.len())
            title="My Journey"
            icon="clapperboard"
            aside="Every stage of the resume, told as a season — select one to see its episodes."
        />

        <div class="rail gutter season-tabs" role="tablist" aria-label="Seasons">
            {tabs}
        </div>

        {move || {
            let idx = active.get().min(series().seasons.len().saturating_sub(1));
            let season = series().seasons[idx].clone();
            let ep_count = season.episodes.len();
            let ep_word = if ep_count == 1 { "Episode" } else { "Episodes" };
            view! {
                <div class="season-panel">
                    <div class="gutter season-meta">
                        <h3 class="season-heading">
                            <span class="text-outline">{format!("S{:02}", season.number)}</span>
                            {season.title.clone()}
                        </h3>
                        <span class="season-period">
                            <Icon name="calendar-days"/>
                            {format!("{} · {} {}", season.period, ep_count, ep_word)}
                        </span>
                    </div>
                    <p class="gutter season-synopsis">{season.synopsis.clone()}</p>

                    <div class="rail-wrap">
                        <div node_ref=rail class="rail gutter season-rail">
                            {season
                                .episodes
                                .into_iter()
                                .enumerate()
                                .map(|(i, ep)| view! { <EpisodeCard episode=ep index=i/> })
                                .collect_view()}
                        </div>
                        <RailButtons rail_ref=rail/>
                    </div>
                </div>
            }
        }}
    }
}

#[component]
fn EpisodeCard(episode: Episode, index: usize) -> impl IntoView {
    let mut parts = episode.code.split_whitespace();
    let season = parts.next().unwrap_or("S01").to_string();
    let ep = parts.next().unwrap_or("E01").to_string();
    let ep_num = ep.trim_start_matches('E').to_string();

    view! {
        <article class="episode-wrap reveal" style=format!("--i:{index}")>
            <Tilt max=7.0 class="episode-tilt">
                <div class="episode-card">
                    <div class="episode-art">
                        <div class="episode-art-bg">
                            <PosterBackdrop palette=episode.palette>
                                <span class="episode-glyph">{ep.clone()}</span>
                            </PosterBackdrop>
                        </div>
                        <div class="episode-badges">
                            <span class="episode-season">{season}</span>
                            <span class="episode-label">{format!("EPISODE {ep_num}")}</span>
                        </div>
                        <h4 class="episode-title">{episode.title.clone()}</h4>
                    </div>
                    <div class="episode-body">
                        <div class="episode-meta">
                            <span class="episode-runtime"><Icon name="clock"/>{episode.runtime.clone()}</span>
                            <span class="episode-play" aria-hidden="true"><Icon name="play"/></span>
                        </div>
                        <p class="episode-desc">{episode.description.clone()}</p>
                        <div class="episode-tags">
                            {episode
                                .tags
                                .into_iter()
                                .map(|t| view! { <span class="tag-pill">{t}</span> })
                                .collect_view()}
                        </div>
                    </div>
                </div>
            </Tilt>
        </article>
    }
}
