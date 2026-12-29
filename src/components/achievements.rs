use crate::components::fx::{RailButtons, SectionHeading, Tilt};
use crate::data::series;
use crate::icons::{issuer_icon, Icon};
use leptos::html;
use leptos::prelude::*;

#[component]
fn Laurel(#[prop(optional)] flip: bool) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 30 64"
            class=if flip { "laurel laurel-flip" } else { "laurel" }
            aria-hidden="true"
        >
            <path d="M26 62C10 52 4 36 8 4" fill="none" stroke="currentColor" stroke-width="1.4" />
            <ellipse cx="9" cy="10" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 9 10)" />
            <ellipse cx="9" cy="18" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 9 18)" />
            <ellipse cx="11.2" cy="26" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 11.2 26)" />
            <ellipse cx="12.8" cy="34" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 12.8 34)" />
            <ellipse cx="14.4" cy="42" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 14.4 42)" />
            <ellipse cx="16" cy="50" rx="5" ry="2.2" fill="currentColor" opacity="0.85" transform="rotate(-40 16 50)" />
        </svg>
    }
}

#[component]
pub fn Achievements() -> impl IntoView {
    let s = series();
    let rail = NodeRef::<html::Div>::new();

    let mut issuers: Vec<String> = Vec::new();
    for c in &s.certifications {
        if !issuers.contains(&c.issuer) {
            issuers.push(c.issuer.clone());
        }
    }

    view! {
        <SectionHeading kicker="Awards season" title="Top Moments" icon="trophy"/>

        <div class="achievements-grid gutter">
            {s.achievements
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    let link = a.link.clone();
                    view! {
                        <div class="award-wrap reveal" style=format!("--i:{i}")>
                            <Tilt max=8.0 class="award-tilt">
                                <article class="award-card">
                                    <div class="award-line" aria-hidden="true"></div>
                                    <div class="award-glow" aria-hidden="true"></div>
                                    <div class="award-laurels">
                                        <Laurel/>
                                        <div class="award-laurel-text">{a.laurel.clone()}</div>
                                        <Laurel flip=true/>
                                    </div>
                                    <h3 class="award-title">{a.title.clone()}</h3>
                                    <p class="award-org">{a.org.clone()}</p>
                                    <p class="award-detail">{a.detail.clone()}</p>
                                    {link.map(|href| {
                                        view! {
                                            <a
                                                class="award-link"
                                                href=href
                                                target="_blank"
                                                rel="noreferrer"
                                                data-cursor="link"
                                            >
                                                "View details"
                                                <Icon name="arrow-up-right"/>
                                            </a>
                                        }
                                    })}
                                </article>
                            </Tilt>
                        </div>
                    }
                })
                .collect_view()}
        </div>

        <div class="certs-block">
            <div class="gutter certs-head">
                <h3 class="certs-title">
                    <Icon name="badge-check"/>
                    "Certified "
                    <span class="certs-count">{format!("· {} credentials", s.certifications.len())}</span>
                </h3>
                <p class="certs-issuers">{issuers.join(" · ")}</p>
            </div>
            <div class="rail-wrap">
                <div node_ref=rail class="rail gutter certs-rail">
                    {s.certifications
                        .iter()
                        .enumerate()
                        .map(|(i, c)| {
                            let classes = "cert-card reveal";
                            let style = format!("--i:{}", i.min(6));
                            let issuer_logo = issuer_icon(&c.issuer);
                            let inner = view! {
                                <div class="cert-top">
                                    <span class="cert-issuer"><Icon name=issuer_logo/>{c.issuer.clone()}</span>
                                    <span class="cert-arrow">
                                        {if c.link.is_some() {
                                            view! { <Icon name="arrow-up-right"/> }.into_any()
                                        } else {
                                            view! { <Icon name="star"/> }.into_any()
                                        }}
                                    </span>
                                </div>
                                <p class="cert-name">{c.name.clone()}</p>
                                <div class="cert-foot">
                                    {c.issued.clone().map(|issued| {
                                        view! { <p class="cert-issued"><Icon name="calendar-days"/>"Issued "{issued}</p> }
                                    })}
                                    {c.skills
                                        .clone()
                                        .filter(|sk| !sk.is_empty())
                                        .map(|sk| view! { <p class="cert-skills">{sk.join(" · ")}</p> })}
                                </div>
                            };
                            match &c.link {
                                Some(href) => view! {
                                    <a
                                        class=classes
                                        style=style
                                        href=href.clone()
                                        target="_blank"
                                        rel="noreferrer"
                                        data-cursor="link"
                                    >
                                        {inner}
                                    </a>
                                }
                                .into_any(),
                                None => view! {
                                    <div class=classes style=style>{inner}</div>
                                }
                                .into_any(),
                            }
                        })
                        .collect_view()}
                </div>
                <RailButtons rail_ref=rail/>
            </div>
        </div>
    }
}
