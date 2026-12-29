use crate::animations::scroll;
use crate::app::AppState;
use crate::components::fx::RailButtons;
use crate::components::poster::PosterBackdrop;
use crate::data::{section_meta, viewer_profile};
use crate::icons::{section_icon, Icon};
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn ContinueWatching(state: AppState) -> impl IntoView {
    let rail = NodeRef::<html::Div>::new();
    view! {
        <section aria-labelledby="continue-title" class="continue-watching">
            <div class="cw-head gutter">
                <h2 id="continue-title" class="cw-title reveal"><Icon name="circle-play"/>"Continue Exploring"</h2>
                <span class="cw-hint"><Icon name="info"/>"Progress shows what you've watched so far"</span>
            </div>
            <div class="rail-wrap">
                <div node_ref=rail class="rail gutter cw-rail">
                    {move || {
                        let pid = state.profile_id.get();
                        viewer_profile(&pid)
                            .order
                            .iter()
                            .enumerate()
                            .map(|(i, id)| {
                                let meta = section_meta(id).cloned().unwrap_or_default();
                                let id_click = id.clone();
                                let id_attr = id.clone();
                                let icon = section_icon(id);
                                view! {
                                    <button
                                        type="button"
                                        class="cw-card reveal"
                                        style=format!("--i:{i}")
                                        data-cursor="play"
                                        on:click=move |_| scroll::scroll_to_id(&id_click, -72.0, true)
                                    >
                                        <div class="cw-thumb">
                                            <div class="cw-art">
                                                <PosterBackdrop palette=meta.palette>
                                                    <span class="cw-glyph"><Icon name=icon/></span>
                                                </PosterBackdrop>
                                            </div>
                                            <div class="cw-content">
                                                <span class="cw-episode">
                                                    {format!("Episode {:02}", i + 1)}
                                                </span>
                                                <span class="cw-card-title">{meta.card.clone()}</span>
                                                <span class="cw-meta">{meta.meta.clone()}</span>
                                            </div>
                                            <span class="cw-play" aria-hidden="true"><Icon name="play"/></span>
                                        </div>
                                        <div class="cw-progress">
                                            <div class="watch-progress" data-watch=id_attr></div>
                                        </div>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>
                <RailButtons rail_ref=rail/>
            </div>
        </section>
    }
}
