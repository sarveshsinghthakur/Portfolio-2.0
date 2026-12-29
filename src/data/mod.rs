//! Central portfolio data. All content comes from the JSON files extracted from
//! the original TypeScript sources; no content is written inside components.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Palette {
    pub from: String,
    pub via: String,
    pub to: String,
    pub accent: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Portrait {
    pub src: String,
    pub src_set: String,
    pub alt: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Links {
    #[serde(default)]
    pub linkedin: String,
    #[serde(default)]
    pub github: String,
    #[serde(default)]
    pub leetcode: String,
    #[serde(default)]
    pub instagram: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GithubStats {
    #[serde(default)]
    pub public_repos: u32,
    #[serde(default)]
    pub followers: u32,
    #[serde(default)]
    pub following: u32,
    #[serde(default)]
    pub joined: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub full_name: String,
    pub display_name: String,
    pub first_name: String,
    pub series_tag: String,
    pub original_label: String,
    pub role: String,
    #[serde(default)]
    pub tagline: Vec<String>,
    pub intro: String,
    pub location: String,
    pub email: String,
    pub phone: String,
    pub website: String,
    pub github_handle: String,
    #[serde(default)]
    pub github_stats: GithubStats,
    #[serde(default)]
    pub links: Links,
    pub resume_pdf: String,
    #[serde(default)]
    pub portrait: Portrait,
    #[serde(default)]
    pub interests: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Education {
    pub school: String,
    pub place: String,
    pub degree: String,
    pub period: String,
    pub score: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Experience {
    pub company: String,
    pub role: String,
    #[serde(default)]
    pub place: Option<String>,
    pub period: String,
    #[serde(default)]
    pub points: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Metric {
    pub value: String,
    pub label: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub title: String,
    pub year: String,
    pub genre: String,
    pub logline: String,
    #[serde(default)]
    pub stack: Vec<String>,
    #[serde(default)]
    pub build: Vec<String>,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub metrics: Vec<Metric>,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub palette: Palette,
    #[serde(default)]
    pub motif: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Achievement {
    pub id: String,
    pub title: String,
    pub org: String,
    pub detail: String,
    pub laurel: String,
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Certification {
    pub issuer: String,
    pub name: String,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub issued: Option<String>,
    #[serde(default)]
    pub skills: Option<Vec<String>>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Skill {
    pub name: String,
    pub mono: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillCategory {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    #[serde(default)]
    pub skills: Vec<Skill>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Episode {
    pub code: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub runtime: String,
    #[serde(default)]
    pub palette: Palette,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Season {
    pub number: u32,
    pub title: String,
    pub period: String,
    pub synopsis: String,
    #[serde(default)]
    pub episodes: Vec<Episode>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct TopPick {
    pub label: String,
    pub title: String,
    pub detail: String,
    #[serde(default)]
    pub palette: Palette,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct IntroSlide {
    pub kicker: String,
    pub title: String,
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub chips: Option<Vec<String>>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct ViewerProfile {
    pub id: String,
    pub name: String,
    pub blurb: String,
    pub color: String,
    #[serde(default)]
    pub order: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct SectionMeta {
    pub nav: String,
    pub card: String,
    pub meta: String,
    #[serde(default)]
    pub palette: Palette,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SeriesData {
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub education: Vec<Education>,
    #[serde(default)]
    pub experience: Vec<Experience>,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub achievements: Vec<Achievement>,
    #[serde(default)]
    pub certifications: Vec<Certification>,
    #[serde(default)]
    pub skill_categories: Vec<SkillCategory>,
    #[serde(default)]
    pub skill_evidence: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub seasons: Vec<Season>,
    #[serde(default)]
    pub top_picks: Vec<TopPick>,
    #[serde(default)]
    pub intro_slides: Vec<IntroSlide>,
    #[serde(default)]
    pub viewer_profiles: Vec<ViewerProfile>,
    #[serde(default)]
    pub section_meta: BTreeMap<String, SectionMeta>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonalInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub short_headline: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub school: String,
    #[serde(default)]
    pub degree: String,
    #[serde(default)]
    pub graduation: String,
    #[serde(default)]
    pub cgpa: String,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub github: String,
    #[serde(default)]
    pub instagram: String,
    #[serde(default)]
    pub linkedin: String,
    #[serde(default)]
    pub leetcode: String,
    #[serde(default)]
    pub portfolio: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct NavItem {
    pub label: String,
    pub href: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct StatItem {
    pub value: String,
    pub label: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Detail {
    pub label: String,
    pub value: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Level {
    pub title: String,
    pub level: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClassicSkill {
    pub title: String,
    pub description: String,
    pub link: String,
    pub link_text: String,
    #[serde(default)]
    pub technologies: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct ClassicExperience {
    pub role: String,
    pub company: String,
    pub duration: String,
    pub summary: String,
    #[serde(default)]
    pub highlights: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClassicEducation {
    pub year: String,
    pub title: String,
    pub institution: String,
    pub description: String,
    pub grade: String,
    pub link: String,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClassicProject {
    pub title: String,
    pub description: String,
    pub category: String,
    #[serde(default)]
    pub technologies: Vec<String>,
    pub github_url: String,
    pub image: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct BlogPost {
    pub id: String,
    pub title: String,
    pub excerpt: String,
    pub read_time: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub paragraphs: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct NameSolved {
    pub name: String,
    pub solved: u32,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct LeetCodeSnapshot {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub ranking: String,
    #[serde(default)]
    pub solved: u32,
    #[serde(default)]
    pub total_submissions: u32,
    #[serde(default)]
    pub easy: u32,
    #[serde(default)]
    pub medium: u32,
    #[serde(default)]
    pub hard: u32,
    #[serde(default)]
    pub total_badges: u32,
    #[serde(default)]
    pub current_badge: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub school: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub languages: Vec<NameSolved>,
    #[serde(default)]
    pub focus_tags: Option<Vec<String>>,
    #[serde(default)]
    pub strong_topics: Vec<NameSolved>,
    #[serde(default)]
    pub last_synced_iso: Option<String>,
    #[serde(default)]
    pub last_synced_label: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClassicData {
    #[serde(default)]
    pub personal_info: PersonalInfo,
    #[serde(default)]
    pub primary_nav_items: Vec<NavItem>,
    #[serde(default)]
    pub social_links: Vec<NavItem>,
    #[serde(default)]
    pub quick_stats: Vec<StatItem>,
    #[serde(default)]
    pub sidebar_details: Vec<Detail>,
    #[serde(default)]
    pub tech_stack: Vec<String>,
    #[serde(default)]
    pub expertise_levels: Vec<Level>,
    #[serde(default)]
    pub hero_roles: Vec<String>,
    #[serde(default)]
    pub expertise_items: Vec<ClassicSkill>,
    #[serde(default)]
    pub experience_items: Vec<ClassicExperience>,
    #[serde(default)]
    pub education_items: Vec<ClassicEducation>,
    #[serde(default)]
    pub project_filters: Vec<String>,
    #[serde(default)]
    pub project_items: Vec<ClassicProject>,
    #[serde(default)]
    pub leetcode_snapshot: LeetCodeSnapshot,
    #[serde(default)]
    pub blog_posts: Vec<BlogPost>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Portfolio {
    #[serde(default)]
    pub series: SeriesData,
    #[serde(default)]
    pub classic: ClassicData,
}

/// The Web3Forms key is the same public frontend key used by the original site.
pub const WEB3FORMS_ACCESS_KEY: &str = "61eec48d-90b9-489b-a580-04d0e323ddab";
pub const WEB3FORMS_ENDPOINT: &str = "https://api.web3forms.com/submit";
pub const PROFILE_STORAGE_KEY: &str = "portfolio-series-profile";

static PORTFOLIO: OnceLock<Portfolio> = OnceLock::new();
static LEETCODE: OnceLock<LeetCodeSnapshot> = OnceLock::new();

pub fn portfolio() -> &'static Portfolio {
    PORTFOLIO.get_or_init(|| {
        serde_json::from_str(include_str!("portfolio.json"))
            .expect("src/data/portfolio.json must be valid portfolio data")
    })
}

pub fn series() -> &'static SeriesData {
    &portfolio().series
}

pub fn classic() -> &'static ClassicData {
    &portfolio().classic
}

/// Live snapshot (`src/data/leetcode.json`, refreshed hourly). If it is empty
/// or unavailable, the classic snapshot from `portfolio.json` is used instead.
pub fn leetcode() -> &'static LeetCodeSnapshot {
    LEETCODE.get_or_init(|| {
        let mut live: LeetCodeSnapshot =
            serde_json::from_str(include_str!("leetcode.json")).unwrap_or_default();
        let fallback = &classic().leetcode_snapshot;
        let live_empty = live.username.is_empty() || live.solved == 0;
        if live_empty {
            let mut snap = fallback.clone();
            if snap.last_synced_label.is_empty() {
                snap.last_synced_label = "Public profile snapshot • Apr 10, 2026".into();
            }
            return snap;
        }
        if live.focus_tags.as_ref().map_or(true, |t| t.is_empty()) {
            live.focus_tags = fallback.focus_tags.clone();
        }
        if live.last_synced_label.is_empty() {
            live.last_synced_label = fallback.last_synced_label.clone();
        }
        live
    })
}

/// Current viewer profile, falling back to the first profile. Order is a list
/// of section ids in the order they are shown.
pub fn viewer_profile(id: &str) -> &'static ViewerProfile {
    let profiles = &series().viewer_profiles;
    profiles
        .iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| &profiles[0])
}

/// (label, href, short glyph) for the navbar and mobile nav.
pub fn profile_links() -> Vec<(String, String, String)> {
    let p = &series().profile;
    vec![
        ("GitHub".into(), p.links.github.clone(), "GH".into()),
        ("LinkedIn".into(), p.links.linkedin.clone(), "in".into()),
        ("LeetCode".into(), p.links.leetcode.clone(), "LC".into()),
        ("Instagram".into(), p.links.instagram.clone(), "IG".into()),
        ("Portfolio".into(), p.website.clone(), "◎".into()),
        ("Email".into(), format!("mailto:{}", p.email), "✉".into()),
    ]
}

pub fn section_ids() -> Vec<String> {
    series().viewer_profiles[0].order.clone()
}

pub fn section_meta(id: &str) -> Option<&'static SectionMeta> {
    series().section_meta.get(id)
}
