use crate::animations::particles;
use crate::animations::scroll;
use crate::animations::transitions::init_hero_scroll;
use crate::animations::webgl;
use crate::app::AppState;
use crate::components::fx::Magnetic;
use crate::components::poster::SeriesMark;
use crate::data::series;
use crate::icons::Icon;
use leptos::prelude::*;

#[component]
pub fn Hero(state: AppState) -> impl IntoView {
    Effect::new(move |_| {
        let particles_cleanup = particles::init("hero-particles", 40, "255,90,110");
        let scroll_cleanup = init_hero_scroll();
        let webgl_cleanup = webgl::init_ambient("hero-webgl");
        crate::animations::keep_until_cleanup(move || {
            drop(particles_cleanup);
            drop(scroll_cleanup);
            drop(webgl_cleanup);
        });
    });

    let s = series();
    let profile = s.profile.clone();
    let meta = vec![
        ("2022 – 2026".to_string(), "calendar-days"),
        ("B.Tech ECE".to_string(), "graduation-cap"),
        (format!("{} Originals", s.projects.len()), "film"),
        (format!("{} Certifications", s.certifications.len()), "badge-check"),
    ];
    let floating = vec![
        (
            s.education.first().map(|e| e.score.clone()).unwrap_or_else(|| "CGPA 7.75".into()),
            "B.Tech ECE".to_string(),
            "chip-1",
            "graduation-cap",
        ),
        (
            s.achievements.first().map(|a| a.title.clone()).unwrap_or_default(),
            s.achievements.first().map(|a| a.org.clone()).unwrap_or_default(),
            "chip-2",
            "trophy",
        ),
        (
            "Python · FastAPI · React".to_string(),
            "Primary stack".to_string(),
            "chip-3",
            "code-xml",
        ),
    ];

    view! {
        <section id="hero" class="hero" data-hero-scroll=true>
            <div class="hero-atmos" aria-hidden="true">
                <div class="hero-glow hero-glow-a"></div>
                <div class="hero-glow hero-glow-b"></div>
            </div>
            <div class="hero-webgl-fallback" aria-hidden="true"></div>
            <canvas id="hero-webgl" class="hero-webgl" aria-hidden="true"></canvas>
            <div class="hero-spotlight" aria-hidden="true"></div>
            <div class="hero-objects" aria-hidden="true">
                <span class="h-obj h-orb"></span>
                <span class="h-obj h-ring h-ring-a"></span>
                <span class="h-obj h-ring h-ring-b"></span>
                <span class="h-obj h-cube">
                    <i class="f1"></i><i class="f2"></i><i class="f3"></i>
                    <i class="f4"></i><i class="f5"></i><i class="f6"></i>
                </span>
                <span class="h-obj h-panel"></span>
            </div>
            <canvas id="hero-particles" class="hero-particles" aria-hidden="true"></canvas>
            <div class="hero-streaks" aria-hidden="true">
                <span class="light-streak streak-1"></span>
                <span class="light-streak streak-2"></span>
                <span class="light-streak streak-3"></span>
            </div>

            <div class="hero-portrait">
                <div class="hero-portrait-inner">
                    <div class="hero-ring" aria-hidden="true"></div>
                    <img
                        class="hero-img"
                        src=profile.portrait.src.clone()
                        srcset=profile.portrait.src_set.clone()
                        sizes="(max-width: 1024px) 100vw, 54vw"
                        alt=profile.portrait.alt.clone()
                        fetchpriority="high"
                        decoding="async"
                        draggable="false"
                    />
                    <div class="hero-rim" aria-hidden="true"></div>
                    {floating
                        .into_iter()
                        .enumerate()
                        .map(|(i, (text, sub, class, icon))| {
                            view! {
                                <div class=format!("float-chip glass {class}") style=format!("--chip-i:{i}")>
                                    <div class="float-chip-inner">
                                        <span class="float-chip-icon"><Icon name=icon/></span>
                                        <div>
                                            <p class="float-chip-text">{text}</p>
                                            <p class="float-chip-sub">{sub}</p>
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <div class="hero-grade-mobile" aria-hidden="true"></div>
            <div class="hero-grade-left" aria-hidden="true"></div>
            <div class="hero-grade-bottom" aria-hidden="true"></div>

            <div class="hero-copy gutter">
                <div class="hero-mark stagger-item" style="--i:0">
                    <SeriesMark/>
                </div>
                <h1 class="hero-name stagger-item" style="--i:1" aria-label=profile.first_name.clone()>
                    <span class="shimmer-text hero-name-letters" aria-hidden="true">
                        {profile
                            .first_name
                            .chars()
                            .enumerate()
                            .map(|(i, ch)| {
                                view! {
                                    <span class="hero-letter" style=format!("--ci:{i}")>
                                        {if ch == ' ' { "\u{00a0}".to_string() } else { ch.to_string() }}
                                    </span>
                                }
                            })
                            .collect_view()}
                    </span>
                </h1>
                <p class="hero-series-tag stagger-item" style="--i:2">
                    {profile.series_tag.clone()}
                </p>

                <div class="hero-meta stagger-item" style="--i:3">
                    <span class="hero-ai"><Icon name="brain-circuit"/>"AI·ML"</span>
                    {meta
                        .into_iter()
                        .enumerate()
                        .map(|(i, (m, icon))| {
                            view! {
                                <span class="hero-meta-item">
                                    {if i > 0 { Some(view! { <span class="hero-dot"></span> }) } else { None }}
                                    <Icon name=icon/>
                                    {m}
                                </span>
                            }
                        })
                        .collect_view()}
                </div>

                <p class="hero-tagline stagger-item" style="--i:4">
                    {profile.tagline.join(" • ")}
                </p>

                <p class="hero-intro stagger-item" style="--i:5">
                    {profile.intro.clone()}
                </p>

                <div class="hero-actions stagger-item" style="--i:6">
                    <Magnetic>
                        <button
                            type="button"
                            class="btn btn-bone"
                            data-cursor="play"
                            on:click=move |_| state.playing.set(true)
                        >
                            <span class="btn-icon"><Icon name="play"/></span>
                            " Play Intro"
                        </button>
                    </Magnetic>
                    <Magnetic>
                        {move || {
                            if state.profile_id.get() == "recruiter" {
                                view! {
                                    <button
                                        type="button"
                                        class="btn btn-glass"
                                        on:click=move |_| state.resume_open.set(true)
                                    >
                                        <span class="btn-icon"><Icon name="download"/></span>
                                        " View Resume"
                                    </button>
                                }
                                .into_any()
                            } else {
                                view! {
                                    <button
                                        type="button"
                                        class="btn btn-glass"
                                        on:click=move |_| scroll::scroll_to_id("originals", -72.0, true)
                                    >
                                        <span class="btn-icon"><Icon name="plus"/></span>
                                        " My Work"
                                    </button>
                                }
                                .into_any()
                            }
                        }}
                    </Magnetic>
                    <button
                        type="button"
                        class="hero-info"
                        aria-label="More info"
                        on:click=move |_| scroll::scroll_to_id("about", -64.0, true)
                    >
                        <Icon name="info"/>
                    </button>
                </div>
            </div>

            <button
                type="button"
                class="hero-scroll"
                aria-label="Scroll to explore"
                on:click=move |_| scroll::scroll_to_id("about", -64.0, true)
            >
                <span class="hero-scroll-label">"SCROLL"</span>
                <span class="hero-scroll-line" aria-hidden="true"></span>
                <span class="hero-scroll-icon"><Icon name="chevron-down"/></span>
            </button>
            <div class="hero-blackout" aria-hidden="true"></div>
        </section>
    }
}
