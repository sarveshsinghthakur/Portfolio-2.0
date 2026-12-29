//! Generated "key art": layered gradients, light falloff and motif, built from
//! each project's palette (no stock imagery).

use crate::data::{Palette, Project};
use leptos::prelude::*;

#[component]
pub fn PosterBackdrop(
    palette: Palette,
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let bg = format!(
        "radial-gradient(120% 90% at 85% 10%, {} 0%, transparent 60%), radial-gradient(90% 80% at 0% 100%, {} 0%, transparent 70%), linear-gradient(160deg, {} 0%, {} 100%)",
        palette.via, palette.from, palette.from, palette.to
    );
    let streak = format!("linear-gradient(90deg, transparent, {}55, transparent)", palette.accent);
    view! {
        <div class=format!("poster {class}") style=format!("background:{bg}") aria-hidden="true">
            <div class="poster-streak" style=format!("background:{streak}")></div>
            <div class="poster-scan"></div>
            {children.map(|c| c())}
            <div class="poster-shade"></div>
        </div>
    }
}

#[component]
pub fn ProjectArt(project: Project, #[prop(optional, into)] class: String) -> impl IntoView {
    let accent = project.palette.accent.clone();
    let gid = format!("g-{}", project.id);
    let motif = project.motif.clone();
    let palette = project.palette.clone();
    let fill_url = format!("url(#{gid})");
    view! {
            <PosterBackdrop palette=palette class=class>
            <svg
                class="project-art-svg"
                viewBox="0 0 400 300"
                preserveAspectRatio="xMidYMid slice"
                data-motif=motif
                aria-hidden="true"
            >
                <defs>
                    <radialGradient id=gid.clone() cx="50%" cy="50%" r="50%">
                        <stop offset="0%" stop-color=accent.clone() stop-opacity="0.55" />
                        <stop offset="100%" stop-color=accent.clone() stop-opacity="0" />
                    </radialGradient>
                </defs>
                <circle cx="290" cy="120" r="130" fill=fill_url />

                // shield motif
                <g class="motif motif-shield" transform="translate(232 40)" fill="none" stroke=accent.clone() stroke-opacity="0.85">
                    <path d="M58 0 L116 22 V78 C116 120 90 146 58 160 C26 146 0 120 0 78 V22 Z" stroke-width="2" />
                    <path d="M58 16 L102 33 V78 C102 111 82 132 58 144 C34 132 14 111 14 78 V33 Z" stroke-width="1" stroke-opacity="0.4" />
                    <line x1="30" x2="86" y1="56" y2="56" stroke-width="3" stroke-linecap="round" stroke-opacity="0.35" />
                    <line x1="30" x2="72" y1="70" y2="70" stroke-width="3" stroke-linecap="round" stroke-opacity="0.45" />
                    <line x1="30" x2="86" y1="84" y2="84" stroke-width="3" stroke-linecap="round" stroke-opacity="0.55" />
                    <line x1="30" x2="72" y1="98" y2="98" stroke-width="3" stroke-linecap="round" stroke-opacity="0.65" />
                    <line x1="30" x2="86" y1="112" y2="112" stroke-width="3" stroke-linecap="round" stroke-opacity="0.75" />
                    <path d="M40 124 l12 12 l26 -28" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" />
                </g>

                // flow motif
                <g class="motif motif-flow" fill="none" stroke=accent.clone()>
                    <rect x="200" y="56" width="150" height="94" rx="12" stroke-width="2" stroke-opacity="0.85" />
                    <rect x="214" y="72" width="28" height="20" rx="4" stroke-opacity="0.7" />
                    <line x1="214" x2="330" y1="124" y2="124" stroke-width="3" stroke-opacity="0.4" stroke-dasharray="18 8" />
                    <g transform="translate(176 196)">
                        <circle cx="16" cy="16" r="16" fill="none" stroke=accent.clone() stroke-width="2" />
                        <path d="M34 16 h46" stroke=accent.clone() stroke-width="2" />
                        <circle cx="96" cy="16" r="16" fill="none" stroke=accent.clone() stroke-width="2" stroke-opacity="0.8" />
                        <path d="M112 8 l38 -22 M112 24 l38 22" stroke=accent.clone() stroke-width="2" stroke-opacity="0.6" />
                        <circle cx="166" cy="-18" r="10" fill=accent.clone() fill-opacity="0.8" />
                        <circle cx="166" cy="50" r="10" fill="none" stroke=accent.clone() stroke-width="2" stroke-opacity="0.5" />
                    </g>
                </g>

                // tenants motif
                <g class="motif motif-tenants" fill="none" stroke=accent.clone()>
                    <rect x="196" y="50" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.4" fill=accent.clone() fill-opacity="0.25" />
                    <rect x="240" y="50" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.65" />
                    <rect x="284" y="50" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.3" />
                    <rect x="328" y="50" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.55" />
                    <rect x="196" y="94" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.65" />
                    <rect x="240" y="94" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.3" fill=accent.clone() fill-opacity="0.25" />
                    <rect x="284" y="94" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.55" />
                    <rect x="328" y="94" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.3" />
                    <rect x="196" y="138" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.3" />
                    <rect x="240" y="138" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.55" />
                    <rect x="284" y="138" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.3" fill=accent.clone() fill-opacity="0.25" />
                    <rect x="328" y="138" width="34" height="34" rx="7" stroke-width="1.6" stroke-opacity="0.55" />
                    <path d="M188 200 h190" stroke-width="2" stroke-opacity="0.7" />
                    <path d="M188 214 h190" stroke-width="1" stroke-opacity="0.35" />
                    <path d="M188 228 h190" stroke-width="1" stroke-opacity="0.2" />
                </g>
            </svg>
        </PosterBackdrop>
    }
}

/// Small platform mark used in the nav, hero and footer.
#[component]
pub fn SeriesMark(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <span class=format!("series-mark {class}")>
            <svg viewBox="0 0 24 32" class="series-mark-svg" aria-hidden="true">
                <path
                    d="M18 6c-1.8-1.8-4-2.6-6.5-2.6C7.6 3.4 5 5.6 5 9c0 7.6 14 4.6 14 11.6 0 3-2.8 5-6.4 5-3 0-5.4-1.2-7.2-3"
                    fill="none"
                    stroke="#e5132b"
                    stroke-width="4"
                    stroke-linecap="round"
                />
            </svg>
            <span class="series-mark-text">"SERIES"</span>
        </span>
    }
}
