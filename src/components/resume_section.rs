use crate::app::AppState;
use crate::components::fx::{Magnetic, SectionHeading};
use crate::data::series;
use crate::icons::Icon;
use leptos::prelude::*;

/// THE FULL STORY — designed resume preview plus view / download actions.
#[component]
pub fn ResumeSection(state: AppState) -> impl IntoView {
    let s = series();
    let cert_count = s.certifications.len();
    let project_count = s.projects.len();
    let cgpa = s
        .education
        .first()
        .map(|e| e.score.replace("CGPA ", ""))
        .unwrap_or_else(|| "7.75".into());
    let open = RwSignal::new(false);

    view! {
        <SectionHeading kicker="The screenplay" title="The Full Story" icon="file-text"/>
        <div class="story-grid gutter">
            <div class="story-sheet reveal">
                <div class="resume-collapse" class:open=move || open.get()>
                    <ResumeSheet/>
                </div>
                <Show when=move || !open.get()>
                    <div class="resume-teaser">
                        <button type="button" class="btn btn-glass btn-pill" on:click=move |_| open.set(true)>
                            "Read the full story"
                            <Icon name="chevron-down"/>
                        </button>
                    </div>
                </Show>
            </div>

            <div class="story-side">
                <p class="story-side-quote">"Every episode, on one page."</p>
                <p class="story-side-text">
                    {format!(
                        "Education, training, projects, achievements and {cert_count} certifications — view it here or take a copy with you."
                    )}
                </p>
                <div class="story-actions">
                    <Magnetic class="w-full">
                        <button
                            type="button"
                            class="btn btn-bone btn-block"
                            data-cursor="view"
                            on:click=move |_| state.resume_open.set(true)
                        >
                            <Icon name="play"/>
                            "View Resume"
                        </button>
                    </Magnetic>
                    <Magnetic class="w-full">
                        <a
                            class="btn btn-glass btn-block"
                            href=s.profile.resume_pdf.clone()
                            download="Sarvesh_Singh_Resume.pdf"
                            data-cursor="link"
                        >
                            <Icon name="download"/>
                            "Download Resume"
                        </a>
                    </Magnetic>
                </div>
                <dl class="story-stats">
                    <div>
                        <dd>{cgpa}</dd>
                        <dt><Icon name="graduation-cap"/>"CGPA"</dt>
                    </div>
                    <div>
                        <dd>{project_count}</dd>
                        <dt><Icon name="film"/>"Originals"</dt>
                    </div>
                    <div>
                        <dd>{cert_count}</dd>
                        <dt><Icon name="badge-check"/>"Certs"</dt>
                    </div>
                </dl>
            </div>
        </div>
    }
}

#[component]
fn SheetHeading(icon: &'static str, children: Children) -> impl IntoView {
    view! { <h4 class="sheet-h"><Icon name=icon/>{children()}</h4> }
}

/// The complete designed resume sheet (also used inside the mobile modal).
#[component]
pub fn ResumeSheet() -> impl IntoView {
    let s = series();
    let p = &s.profile;
    let tel = format!("tel:{}", p.phone.replace(' ', ""));
    let mail = format!("mailto:{}", p.email);

    let skill_lines = s
        .skill_categories
        .iter()
        .map(|c| {
            (
                c.title.clone(),
                c.skills.iter().map(|sk| sk.name.clone()).collect::<Vec<_>>().join(", "),
            )
        })
        .collect::<Vec<_>>();

    let mut issuer_order: Vec<String> = Vec::new();
    for c in &s.certifications {
        if !issuer_order.contains(&c.issuer) {
            issuer_order.push(c.issuer.clone());
        }
    }
    let cert_summary = issuer_order
        .iter()
        .map(|iss| {
            let names: Vec<String> = s
                .certifications
                .iter()
                .filter(|c| &c.issuer == iss)
                .map(|c| c.name.clone())
                .collect();
            format!("{iss}: {}", names.join(", "))
        })
        .collect::<Vec<_>>()
        .join(" · ");

    view! {
        <article class="resume-sheet">
            <div class="resume-sheet-tick" aria-hidden="true"></div>
            <header class="sheet-header">
                <div>
                    <p class="sheet-starring">"STARRING"</p>
                    <h3 class="sheet-name">{p.full_name.clone()}</h3>
                </div>
                <div class="sheet-contact">
                    <a href=mail.clone()><Icon name="mail"/>{p.email.clone()}</a>
                    " · "
                    <a href=tel.clone()><Icon name="phone"/>{p.phone.clone()}</a>
                    " · "
                    <a href=p.website.clone() target="_blank" rel="noreferrer"><Icon name="globe"/>"Portfolio"</a>
                    " · "
                    <a href=p.links.linkedin.clone() target="_blank" rel="noreferrer"><Icon name="linkedin"/>"LinkedIn"</a>
                    " · "
                    <a href=p.links.github.clone() target="_blank" rel="noreferrer"><Icon name="github"/>"GitHub"</a>
                    " · "
                    <a href=p.links.leetcode.clone() target="_blank" rel="noreferrer"><Icon name="leetcode"/>"LeetCode"</a>
                    " · "
                    <a href=p.links.instagram.clone() target="_blank" rel="noreferrer"><Icon name="instagram"/>"Instagram"</a>
                </div>
            </header>

            <div class="sheet-grid">
                <div>
                    <SheetHeading icon="graduation-cap">"Education"</SheetHeading>
                    {s.education
                        .iter()
                        .map(|e| {
                            view! {
                                <div class="sheet-entry">
                                    <div class="sheet-row">
                                        <p class="sheet-strong">{format!("{}, {}", e.school, e.place)}</p>
                                        <p class="sheet-period">{e.period.clone()}</p>
                                    </div>
                                    <p class="sheet-muted">
                                        {e.degree.clone()}" · "
                                        <span class="sheet-score">{e.score.clone()}</span>
                                    </p>
                                </div>
                            }
                        })
                        .collect_view()}

                    <SheetHeading icon="briefcase-business">"Work Experience"</SheetHeading>
                    {s.experience
                        .iter()
                        .map(|x| {
                            view! {
                                <div class="sheet-job">
                                    <div class="sheet-row">
                                        <p class="sheet-strong">{format!("{} — {}", x.company, x.role)}</p>
                                        <p class="sheet-period">{x.period.clone()}</p>
                                    </div>
                                    <ul class="sheet-points">
                                        {x.points
                                            .iter()
                                            .map(|pt| {
                                                view! {
                                                    <li>
                                                        <span class="sheet-bullet" aria-hidden="true"></span>
                                                        {pt.clone()}
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </div>
                            }
                        })
                        .collect_view()}

                    <SheetHeading icon="folders">"Projects"</SheetHeading>
                    {s.projects
                        .iter()
                        .map(|pr| {
                            view! {
                                <div class="sheet-project">
                                    <div class="sheet-row">
                                        <p class="sheet-strong">{pr.title.clone()}</p>
                                        <p class="sheet-period">{pr.year.clone()}</p>
                                    </div>
                                    <p class="sheet-muted">{pr.stack.join(", ")}</p>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>

                <div>
                    <SheetHeading icon="cpu">"Skills"</SheetHeading>
                    <div class="sheet-skills">
                        {skill_lines
                            .into_iter()
                            .map(|(title, names)| {
                                view! {
                                    <p class="sheet-muted">
                                        <span class="sheet-score">{title}": "</span>
                                        {names}
                                    </p>
                                }
                            })
                            .collect_view()}
                    </div>

                    <SheetHeading icon="trophy">"Achievements"</SheetHeading>
                    <ul class="sheet-achievements">
                        {s.achievements
                            .iter()
                            .map(|a| {
                                view! {
                                    <li>
                                        <span class="sheet-score">{format!("{} — {}. ", a.title, a.org)}</span>
                                        {a.detail.clone()}
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>

                    <SheetHeading icon="badge-check">"Certifications"</SheetHeading>
                    <p class="sheet-muted">{cert_summary}</p>
                </div>
            </div>
        </article>
    }
}
