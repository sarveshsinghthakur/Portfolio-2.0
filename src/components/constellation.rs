//! Skills — the original category tabs + evidence cards (kept intact) plus an
//! additional interactive 3D technology constellation rendered with canvas
//! connection lines and DOM nodes. No data is invented: every node is a skill
//! from `src/data/portfolio.json`.

use crate::animations::constellation as engine;
use crate::components::fx::SectionHeading;
use crate::data::{series, Skill};
use crate::icons::{category_icon, skill_icon, Icon};
use leptos::html;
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

        <SkillConstellation/>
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
            class="skill-card spotlight"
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

#[derive(Clone)]
struct NodeData {
    name: String,
    cat: usize,
    icon: &'static str,
    note: String,
    evidence: usize,
    hue: &'static str,
}

/// Additional technology visualization: a draggable, orbiting 3D constellation.
/// Nodes are real skills; lines join nearby skills across categories.
#[component]
fn SkillConstellation() -> impl IntoView {
    let s = series();
    let mut nodes: Vec<NodeData> = Vec::new();
    for (ci, cat) in s.skill_categories.iter().enumerate() {
        for skill in &cat.skills {
            let evidence = s.skill_evidence.get(&skill.name).map(|v| v.len()).unwrap_or(0);
            nodes.push(NodeData {
                name: skill.name.clone(),
                cat: ci,
                icon: skill_icon(&skill.name),
                note: skill.note.clone().unwrap_or_default(),
                evidence,
                hue: HUES[ci % HUES.len()],
            });
        }
    }
    let count = nodes.len();
    let initial = engine::projected_positions(count);
    let stage_ref = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        let _ = stage_ref.get();
        let cleanup = engine::init("constellation-stage", "constellation-lines", count);
        crate::animations::keep_until_cleanup(move || drop(cleanup));
    });

    let active_cat = RwSignal::new(None::<usize>);
    let cats = s.skill_categories.clone();

    view! {
        <div class="constellation-block gutter">
            <div class="constellation-head">
                <div>
                    <p class="kicker">
                        <span class="kicker-line"></span>
                        <span class="kicker-icon"><Icon name="network"/></span>
                        "Technology Constellation"
                    </p>
                    <h3 class="constellation-title">
                        "Every skill, in orbit. Drag to rotate — hover or focus a node for details."
                    </h3>
                </div>
                <div class="constellation-filters rail" role="group" aria-label="Filter constellation by category">
                    <button
                        type="button"
                        class="constellation-filter"
                        class:active=move || active_cat.get().is_none()
                        on:click=move |_| active_cat.set(None)
                    >
                        "All"
                        <span class="constellation-filter-count">{count}</span>
                    </button>
                    {cats
                        .iter()
                        .enumerate()
                        .map(|(ci, c)| {
                            let title = c.title.clone();
                            let total = c.skills.len();
                            let hue = HUES[ci % HUES.len()];
                            let icon = category_icon(&c.id);
                            view! {
                                <button
                                    type="button"
                                    class="constellation-filter"
                                    class:active=move || active_cat.get() == Some(ci)
                                    style=format!("--hue:{hue}")
                                    on:click=move |_| {
                                        active_cat.update(|v| {
                                            *v = if *v == Some(ci) { None } else { Some(ci) };
                                        })
                                    }
                                >
                                    <Icon name=icon/>
                                    {title}
                                    <span class="constellation-filter-count">{total}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <div
                id="constellation-stage"
                class="constellation-stage"
                node_ref=stage_ref
                data-cursor="drag"
                role="application"
                aria-label="Interactive 3D skill constellation. Drag or use arrow keys to rotate. Tab to each technology for details."
                tabindex="0"
            >
                <div class="constellation-glow" aria-hidden="true"></div>
                <canvas id="constellation-lines" class="constellation-lines" aria-hidden="true"></canvas>
                {nodes
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let index = i as u32;
                        let cat = n.cat;
                        let (tx, ty, scale, opacity) = initial.get(i).copied().unwrap_or((0.0, 0.0, 0.5, 0.5));
                        let style = format!(
                            "--hue:{}; transform: translate(-50%,-50%) translate3d({tx:.1}px,{ty:.1}px,0) scale({scale:.3}); opacity:{opacity:.2}",
                            n.hue
                        );
                        let tip = if n.note.is_empty() {
                            format!("{} skill", n.evidence + 1)
                        } else {
                            n.note.clone()
                        };
                        let ev_text = if n.evidence > 0 {
                            format!("Shows up in {} project{} and certification evidence", n.evidence, if n.evidence == 1 { "" } else { "s" })
                        } else {
                            String::new()
                        };
                        view! {
                            <button
                                type="button"
                                class="constellation-node"
                                class:dim=move || active_cat.get().map_or(false, |c| c != cat)
                                style=style
                                data-constellation-node=index
                                data-cat=cat
                                aria-label=format!("{}: {}", n.name, tip)
                            >
                                <span class="constellation-node-icon"><Icon name=n.icon/></span>
                                <span class="constellation-node-name">{n.name.clone()}</span>
                                <span class="constellation-tip" role="tooltip">
                                    <span class="constellation-tip-name">{n.name.clone()}</span>
                                    {(!tip.is_empty()).then(|| view! { <span class="constellation-tip-note">{tip.clone()}</span> })}
                                    {(!ev_text.is_empty()).then(|| view! { <span class="constellation-tip-ev">{ev_text.clone()}</span> })}
                                </span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
