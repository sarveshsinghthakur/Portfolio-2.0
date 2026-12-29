use crate::animations::{key_of, listen_window, set_timeout};
use crate::app::AppState;
use crate::components::fx::{focus_id, Magnetic};
use crate::components::poster::ProjectArt;
use crate::data::series;
use crate::icons::{skill_icon, Icon};
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn ProjectModal(state: AppState, index: usize) -> impl IntoView {
    let s = series();
    let total = s.projects.len();
    let project = s.projects[index.min(total.saturating_sub(1))].clone();
    let close = move || state.project.set(None);
    let scroller = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        set_timeout(40, move || focus_id("project-close"));
        let guard = listen_window("keydown", move |ev| {
            match key_of(&ev).as_str() {
                "Escape" => state.project.set(None),
                "ArrowLeft" => {
                    ev.prevent_default();
                    let prev = (index + total - 1) % total;
                    state.project.set(Some(prev));
                }
                "ArrowRight" => {
                    ev.prevent_default();
                    let next = (index + 1) % total;
                    state.project.set(Some(next));
                }
                _ => {}
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    let prev_idx = (index + total - 1) % total;
    let next_idx = (index + 1) % total;
    let prev_title = s.projects[prev_idx].title.clone();
    let next_title = s.projects[next_idx].title.clone();
    let prev_aria = format!("Previous project: {prev_title}");
    let next_aria = format!("Next project: {next_title}");

    // Reset modal scroll when switching to another project.
    Effect::new(move |_| {
        let _ = state.project.get();
        if let Some(el) = scroller.get() {
            el.set_scroll_top(0);
        }
    });

    let art_project = project.clone();
    let aria_id = format!("title-{}-modal", project.id);
    let title_id = aria_id.clone();
    let more: Vec<(usize, crate::data::Project)> = s
        .projects
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != index)
        .map(|(i, p)| (i, p.clone()))
        .collect();

    view! {
        <div class="modal project-modal" role="dialog" aria-modal="true" aria-labelledby=aria_id>
            <div class="modal-dim" on:click=move |_| close()></div>
            <div class="modal-scroller" node_ref=scroller on:click=move |_| close()>
                <div class="project-modal-panel" on:click=|ev| ev.stop_propagation()>
                    <div class="modal-billboard">
                        <div class="modal-art">
                            <ProjectArt project=art_project/>
                        </div>
                        <div class="modal-billboard-shade" aria-hidden="true"></div>
                        <button
                            id="project-close"
                            type="button"
                            class="modal-close"
                            data-cursor="close"
                            aria-label="Close project"
                            on:click=move |_| close()
                        >
                            <Icon name="x"/>
                        </button>
                        <div class="modal-billboard-copy">
                            <p class="modal-original">
                                <span class="modal-s">"S"</span>
                                " ORIGINAL"
                            </p>
                            <h2 id=title_id class="modal-title">{project.title.clone()}</h2>
                        </div>
                    </div>

                    <div class="modal-body">
                        <div class="modal-nav">
                            <button
                                type="button"
                                class="modal-nav-btn modal-nav-prev"
                                aria-label=prev_aria
                                data-cursor="link"
                                on:click=move |_| state.project.set(Some(prev_idx))
                            >
                                <span class="modal-nav-icon"><Icon name="arrow-left"/></span>
                                <span class="modal-nav-copy">
                                    <span class="modal-nav-kicker">"PREVIOUS"</span>
                                    <span class="modal-nav-title">{prev_title}</span>
                                </span>
                            </button>
                            <button
                                type="button"
                                class="modal-nav-btn modal-nav-next"
                                aria-label=next_aria
                                data-cursor="link"
                                on:click=move |_| state.project.set(Some(next_idx))
                            >
                                <span class="modal-nav-copy">
                                    <span class="modal-nav-kicker">"NEXT"</span>
                                    <span class="modal-nav-title">{next_title}</span>
                                </span>
                                <span class="modal-nav-icon"><Icon name="arrow-right"/></span>
                            </button>
                        </div>
                        <div class="modal-meta">
                            <span class="modal-year"><Icon name="calendar-days"/>{project.year.clone()}</span>
                            <span class="modal-dot"></span>
                            <span><Icon name="clapperboard"/>{project.genre.clone()}</span>
                        </div>

                        <p class="modal-logline">{project.logline.clone()}</p>

                        {project.github.clone().map(|gh| {
                            view! {
                                <div class="modal-github">
                                    <Magnetic>
                                        <a
                                            class="btn btn-bone"
                                            href=gh
                                            target="_blank"
                                            rel="noreferrer"
                                            data-cursor="link"
                                        >
                                            <Icon name="github"/>
                                            "GitHub"
                                            <Icon name="arrow-up-right"/>
                                        </a>
                                    </Magnetic>
                                </div>
                            }
                        })}

                        <section class="modal-section">
                            <h3 class="modal-h"><Icon name="target"/>"Result / Impact"</h3>
                            <div class="metrics-grid">
                                {project
                                    .metrics
                                    .iter()
                                    .enumerate()
                                    .map(|(i, m)| {
                                        let value_style = if i == 0 {
                                            format!("color:{}", project.palette.accent)
                                        } else {
                                            String::new()
                                        };
                                        view! {
                                            <div class="metric">
                                                <p class="metric-value" style=value_style>{m.value.clone()}</p>
                                                <p class="metric-label">{m.label.clone()}</p>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </section>

                        <div class="modal-two-col">
                            <section class="modal-section">
                                <h3 class="modal-h"><Icon name="wrench"/>"My Contribution"</h3>
                                <ul class="modal-build">
                                    {project
                                        .build
                                        .iter()
                                        .map(|b| {
                                            let dot_style = format!("background:{}", project.palette.accent);
                                            view! {
                                                <li>
                                                    <span class="modal-bullet" style=dot_style aria-hidden="true"></span>
                                                    {b.clone()}
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            </section>
                            <div>
                                <section class="modal-section">
                                    <h3 class="modal-h"><Icon name="layers"/>"Tech Stack"</h3>
                                    <div class="modal-stack">
                                        {project
                                            .stack
                                            .iter()
                                            .map(|t| {
                                                let icon = skill_icon(t);
                                                view! { <span class="chip glass"><Icon name=icon/>{t.clone()}</span> }
                                            })
                                            .collect_view()}
                                    </div>
                                </section>
                                <section class="modal-section">
                                    <h3 class="modal-h"><Icon name="sparkles"/>"Key Features"</h3>
                                    <ul class="modal-features">
                                        {project
                                            .features
                                            .iter()
                                            .map(|f| {
                                                view! {
                                                    <li>
                                                        <span class="modal-check"><Icon name="check"/></span>
                                                        {f.clone()}
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </section>
                            </div>
                        </div>

                        <section class="modal-more">
                            <h3 class="modal-more-title"><Icon name="film"/>"More Originals"</h3>
                            <div class="modal-more-grid">
                                {more
                                    .into_iter()
                                    .map(|(j, p)| {
                                        let art = p.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class="more-card"
                                                data-cursor="view"
                                                on:click=move |_| state.project.set(Some(j))
                                            >
                                                <div class="more-art">
                                                    <ProjectArt project=art/>
                                                </div>
                                                <div class="more-copy">
                                                    <p class="more-genre">{p.genre.clone()}</p>
                                                    <p class="more-title">{p.title.clone()}</p>
                                                </div>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </section>
                    </div>
                </div>
            </div>
        </div>
    }
}
