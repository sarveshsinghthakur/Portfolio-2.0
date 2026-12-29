use crate::components::fx::SectionHeading;
use crate::data::{series, Skill};
use crate::icons::{category_icon, skill_icon, Icon};
use leptos::prelude::*;

const HUES: [&str; 7] = ["#ff3d5a", "#4cc9ff", "#46e3a8", "#ffb547", "#b98bff", "#ff8a5c", "#7ee0ff"];

#[component]
pub fn Skills() -> impl IntoView {
    let cats = &series().skill_categories;
    let active = RwSignal::new(0usize);

    view! {
        <SectionHeading
            kicker="Genres"
            title="My Skill Universe"
            icon="cpu"
            aside="Hover or tap a skill to see where it shows up across projects and certifications."
        />

        <div class="skills-grid gutter">
            <div class="skill-tabs rail" role="tablist" aria-label="Skill categories">
                {cats
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let title = c.title.clone();
                        let sub = format!("{} skills · {}", c.skills.len(), c.subtitle);
                        let hue = HUES[i % HUES.len()];
                        let icon = category_icon(&c.id);
                        view! {
                            <button
                                type="button"
                                role="tab"
                                class="skill-tab"
                                class:active=move || active.get() == i
                                aria-selected=move || if active.get() == i { "true" } else { "false" }
                                style=format!("--hue:{hue}")
                                on:click=move |_| active.set(i)
                            >
                                <span class="skill-tab-bar" aria-hidden="true"></span>
                                <span class="skill-tab-title"><Icon name=icon/>{title}</span>
                                <span class="skill-tab-sub">{sub}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="skill-panel">
                {move || {
                    let idx = active.get().min(series().skill_categories.len().saturating_sub(1));
                    let cat = series().skill_categories[idx].clone();
                    let hue = HUES[idx % HUES.len()];
                    let title = cat.title.clone();
                    let subtitle = cat.subtitle.clone();
                    view! {
                        <div class="skill-panel-inner">
                            <p class="skill-panel-desc">
                                <span class="skill-panel-name">{title}</span>
                                " — "
                                {subtitle}
                            </p>
                            <div class="skill-cards">
                                {cat.skills
                                    .into_iter()
                                    .map(|s| view! { <SkillCard skill=s hue=hue/> })
                                    .collect_view()}
                            </div>
                        </div>
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn SkillCard(skill: Skill, hue: &'static str) -> impl IntoView {
    let open = RwSignal::new(false);
    let evidence = series().skill_evidence.get(&skill.name).cloned().unwrap_or_default();
    let has_evidence = !evidence.is_empty();
    let evidence_text = evidence.join(" · ");
    let style = format!("--hue:{hue}");
    let icon = skill_icon(&skill.name);

    view! {
        <button
            type="button"
            class="skill-card"
            class:open=move || open.get()
            style=style
            aria-expanded=move || if open.get() { "true" } else { "false" }
            on:pointerenter=move |_| {
                if has_evidence {
                    open.set(true);
                }
            }
            on:pointerleave=move |_| open.set(false)
            on:click=move |_| open.update(|o| *o = !*o)
        >
            <span class="skill-glow" aria-hidden="true"></span>
            <span class="skill-mono" aria-hidden="true"><Icon name=icon/></span>
            <span class="skill-name-wrap">
                <span class="skill-name">{skill.name.clone()}</span>
                {skill.note.map(|n| view! { <span class="skill-note">{n}</span> })}
            </span>
            <span class="skill-evidence-wrap">
                <span class="skill-evidence">{evidence_text}</span>
            </span>
        </button>
    }
}
