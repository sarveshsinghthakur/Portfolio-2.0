use crate::components::fx::{RailButtons, SectionHeading};
use crate::components::poster::PosterBackdrop;
use crate::data::series;
use crate::icons::Icon;
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn TopPicks() -> impl IntoView {
    let rail = NodeRef::<html::Div>::new();
    let picks = &series().top_picks;
    let total = picks.len();
    view! {
        <SectionHeading kicker=format!("Top {} · from the resume", total) title="Sarvesh's Top Picks" icon="star"/>
        <div class="rail-wrap">
            <div node_ref=rail class="rail gutter picks-rail">
                {picks
                    .iter()
                    .enumerate()
                    .map(|(i, pick)| {
                        let is_last = i + 1 == total;
                        view! {
                            <div class="pick reveal" style=format!("--i:{i}")>
                                <span
                                    class="pick-number text-outline"
                                    class:last=is_last
                                    aria-hidden="true"
                                >
                                    {i + 1}
                                </span>
                                <div class="pick-card">
                                    <div class="pick-art">
                                        <PosterBackdrop palette=pick.palette.clone()/>
                                    </div>
                                    <div class="pick-content">
                                        <span class="pick-label"><Icon name="medal"/>{pick.label.clone()}</span>
                                        <div>
                                            <p class="pick-title">{pick.title.clone()}</p>
                                            <p class="pick-detail">{pick.detail.clone()}</p>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
            <RailButtons rail_ref=rail/>
        </div>
    }
}
