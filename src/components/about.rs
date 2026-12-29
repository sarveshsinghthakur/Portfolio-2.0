use crate::components::fx::{SectionHeading, Tilt};
use crate::data::series;
use crate::icons::{fact_icon, interest_icon, Icon};
use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    let s = series();
    let profile = &s.profile;
    let edu = s.education.first();
    let exp = s.experience.first();

    let facts: Vec<(String, String, String, Option<String>)> = vec![
        (
            "Education".into(),
            "B.Tech, ECE".into(),
            format!(
                "DCRUST University · {}",
                edu.map(|e| e.score.clone()).unwrap_or_else(|| "CGPA 7.75".into())
            ),
            None,
        ),
        (
            "Current role".into(),
            exp.map(|e| e.role.clone()).unwrap_or_default(),
            format!(
                "{} · {}",
                exp.map(|e| e.company.clone()).unwrap_or_default(),
                exp.map(|e| e.period.clone()).unwrap_or_default()
            ),
            None,
        ),
        (
            "Primary language".into(),
            "Python".into(),
            "with JavaScript, TypeScript, C++".into(),
            None,
        ),
        (
            "Based in".into(),
            profile.location.clone(),
            "India".into(),
            None,
        ),
        (
            "GitHub".into(),
            format!("{} public repos", profile.github_stats.public_repos),
            format!(
                "@{} · {} followers",
                profile.github_handle, profile.github_stats.followers
            ),
            Some(profile.links.github.clone()),
        ),
        (
            "Portfolio".into(),
            "Live on the web".into(),
            profile.website.replace("https://", ""),
            Some(profile.website.clone()),
        ),
    ];

    let portrait = profile.portrait.clone();
    let display_name = profile.display_name.clone();
    let intro = profile.intro.clone();
    let full_name = profile.full_name.clone();
    let interests = profile.interests.clone();

    view! {
        <SectionHeading kicker="The Pilot" title="About Me" icon="user-round"/>
        <div class="about-grid gutter">
            <div class="about-art reveal">
                <Tilt max=5.0 class="about-tilt">
                    <div class="about-card">
                        <div class="about-card-bg" aria-hidden="true"></div>
                        <div class="about-card-grid" aria-hidden="true"></div>
                        <img
                            src=portrait.src
                            srcset=portrait.src_set
                            sizes="(max-width: 1024px) 90vw, 40vw"
                            alt=portrait.alt
                            loading="lazy"
                            decoding="async"
                        />
                        <div class="about-card-shade" aria-hidden="true"></div>
                        <div class="about-card-caption">
                            <div>
                                <p class="about-starring">"STARRING"</p>
                                <p class="about-name">{display_name}</p>
                            </div>
                            <span class="about-season"><Icon name="clapperboard"/>"S01–S05"</span>
                        </div>
                    </div>
                    <span class="about-float about-float-1 glass"><Icon name="code-xml"/>"Python"</span>
                    <span class="about-float about-float-2 glass"><Icon name="zap"/>"FastAPI"</span>
                    <span class="about-float about-float-3 glass"><Icon name="layers"/>"React"</span>
                </Tilt>
            </div>

            <div class="about-copy">
                <p class="about-quote reveal">"“"{intro}"”"</p>
                <p class="about-attribution reveal">"— "{full_name}</p>

                <dl class="about-facts reveal">
                    {facts
                        .into_iter()
                        .map(|(k, v, sub, href)| {
                            let v_display = v.clone();
                            let icon = fact_icon(&k);
                            view! {
                                <div class="about-fact">
                                    <dt><Icon name=icon/>{k}</dt>
                                    <dd class="about-fact-value">
                                        {match href {
                                            Some(link) => view! {
                                                <a href=link target="_blank" rel="noreferrer" data-cursor="link">
                                                    {v_display}
                                                    <Icon name="arrow-up-right"/>
                                                </a>
                                            }.into_any(),
                                            None => view! { {v_display} }.into_any(),
                                        }}
                                    </dd>
                                    <dd class="about-fact-sub">{sub}</dd>
                                </div>
                            }
                        })
                        .collect_view()}
                </dl>

                <div class="about-interests reveal">
                    <p class="about-interests-label">"Interests"</p>
                    <div class="about-chips">
                        {interests
                            .into_iter()
                            .map(|i| {
                                let icon = interest_icon(&i);
                                view! { <span class="chip glass"><Icon name=icon/>{i}</span> }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </div>
    }
}
