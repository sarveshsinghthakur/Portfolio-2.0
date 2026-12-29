//! Real SVG icons fetched from the web: Lucide (UI icons, ISC) and
//! Simple Icons / Bootstrap Icons (brand logos). All files are local in
//! `src/icons/` so the static site needs no external icon network requests.

use leptos::prelude::*;

fn lucide_svg(name: &str) -> Option<&'static str> {
    Some(match name {
        "activity" => include_str!("lucide/activity.svg"),
        "arrow-left" => include_str!("lucide/arrow-left.svg"),
        "arrow-right" => include_str!("lucide/arrow-right.svg"),
        "arrow-up" => include_str!("lucide/arrow-up.svg"),
        "arrow-up-right" => include_str!("lucide/arrow-up-right.svg"),
        "at-sign" => include_str!("lucide/at-sign.svg"),
        "award" => include_str!("lucide/award.svg"),
        "badge-check" => include_str!("lucide/badge-check.svg"),
        "book-open" => include_str!("lucide/book-open.svg"),
        "bot" => include_str!("lucide/bot.svg"),
        "boxes" => include_str!("lucide/boxes.svg"),
        "brain-circuit" => include_str!("lucide/brain-circuit.svg"),
        "briefcase-business" => include_str!("lucide/briefcase-business.svg"),
        "calendar-days" => include_str!("lucide/calendar-days.svg"),
        "chart-column" => include_str!("lucide/chart-column.svg"),
        "chart-line" => include_str!("lucide/chart-line.svg"),
        "check" => include_str!("lucide/check.svg"),
        "chevron-down" => include_str!("lucide/chevron-down.svg"),
        "chevron-left" => include_str!("lucide/chevron-left.svg"),
        "chevron-right" => include_str!("lucide/chevron-right.svg"),
        "circle-alert" => include_str!("lucide/circle-alert.svg"),
        "circle-check" => include_str!("lucide/circle-check.svg"),
        "circle-play" => include_str!("lucide/circle-play.svg"),
        "clapperboard" => include_str!("lucide/clapperboard.svg"),
        "clock" => include_str!("lucide/clock.svg"),
        "cloud" => include_str!("lucide/cloud.svg"),
        "code" => include_str!("lucide/code.svg"),
        "code-xml" => include_str!("lucide/code-xml.svg"),
        "coffee" => include_str!("lucide/coffee.svg"),
        "compass" => include_str!("lucide/compass.svg"),
        "copy" => include_str!("lucide/copy.svg"),
        "cpu" => include_str!("lucide/cpu.svg"),
        "database" => include_str!("lucide/database.svg"),
        "download" => include_str!("lucide/download.svg"),
        "external-link" => include_str!("lucide/external-link.svg"),
        "eye" => include_str!("lucide/eye.svg"),
        "feather" => include_str!("lucide/feather.svg"),
        "film" => include_str!("lucide/film.svg"),
        "file-text" => include_str!("lucide/file-text.svg"),
        "filter" => include_str!("lucide/filter.svg"),
        "flame" => include_str!("lucide/flame.svg"),
        "folders" => include_str!("lucide/folders.svg"),
        "git-branch" => include_str!("lucide/git-branch.svg"),
        "globe" => include_str!("lucide/globe.svg"),
        "graduation-cap" => include_str!("lucide/graduation-cap.svg"),
        "hash" => include_str!("lucide/hash.svg"),
        "heart" => include_str!("lucide/heart.svg"),
        "hourglass" => include_str!("lucide/hourglass.svg"),
        "house" => include_str!("lucide/house.svg"),
        "info" => include_str!("lucide/info.svg"),
        "layers" => include_str!("lucide/layers.svg"),
        "layout-dashboard" => include_str!("lucide/layout-dashboard.svg"),
        "layout-grid" => include_str!("lucide/layout-grid.svg"),
        "link" => include_str!("lucide/link.svg"),
        "list" => include_str!("lucide/list.svg"),
        "lock-keyhole" => include_str!("lucide/lock-keyhole.svg"),
        "mail" => include_str!("lucide/mail.svg"),
        "mail-open" => include_str!("lucide/mail-open.svg"),
        "map-pin" => include_str!("lucide/map-pin.svg"),
        "medal" => include_str!("lucide/medal.svg"),
        "menu" => include_str!("lucide/menu.svg"),
        "message-square" => include_str!("lucide/message-square.svg"),
        "monitor" => include_str!("lucide/monitor.svg"),
        "mouse-pointer-click" => include_str!("lucide/mouse-pointer-click.svg"),
        "move-right" => include_str!("lucide/move-right.svg"),
        "network" => include_str!("lucide/network.svg"),
        "newspaper" => include_str!("lucide/newspaper.svg"),
        "package" => include_str!("lucide/package.svg"),
        "panel-top" => include_str!("lucide/panel-top.svg"),
        "pause" => include_str!("lucide/pause.svg"),
        "phone" => include_str!("lucide/phone.svg"),
        "play" => include_str!("lucide/play.svg"),
        "plus" => include_str!("lucide/plus.svg"),
        "quote" => include_str!("lucide/quote.svg"),
        "rocket" => include_str!("lucide/rocket.svg"),
        "rotate-ccw" => include_str!("lucide/rotate-ccw.svg"),
        "search" => include_str!("lucide/search.svg"),
        "send" => include_str!("lucide/send.svg"),
        "server" => include_str!("lucide/server.svg"),
        "shield-check" => include_str!("lucide/shield-check.svg"),
        "skip-forward" => include_str!("lucide/skip-forward.svg"),
        "smartphone" => include_str!("lucide/smartphone.svg"),
        "sparkles" => include_str!("lucide/sparkles.svg"),
        "star" => include_str!("lucide/star.svg"),
        "tag" => include_str!("lucide/tag.svg"),
        "target" => include_str!("lucide/target.svg"),
        "terminal" => include_str!("lucide/terminal.svg"),
        "trophy" => include_str!("lucide/trophy.svg"),
        "user" => include_str!("lucide/user.svg"),
        "user-round" => include_str!("lucide/user-round.svg"),
        "users" => include_str!("lucide/users.svg"),
        "volume-2" => include_str!("lucide/volume-2.svg"),
        "workflow" => include_str!("lucide/workflow.svg"),
        "wrench" => include_str!("lucide/wrench.svg"),
        "x" => include_str!("lucide/x.svg"),
        "zap" => include_str!("lucide/zap.svg"),
        _ => return None,
    })
}

fn brand_svg(name: &str) -> Option<&'static str> {
    Some(match name {
        "anthropic" => include_str!("brand/anthropic.svg"),
        "c" => include_str!("brand/c.svg"),
        "cplusplus" => include_str!("brand/cplusplus.svg"),
        "css" => include_str!("brand/css.svg"),
        "django" => include_str!("brand/django.svg"),
        "docker" => include_str!("brand/docker.svg"),
        "express" => include_str!("brand/express.svg"),
        "firebase" => include_str!("brand/firebase.svg"),
        "fastapi" => include_str!("brand/fastapi.svg"),
        "flask" => include_str!("brand/flask.svg"),
        "geeksforgeeks" => include_str!("brand/geeksforgeeks.svg"),
        "git" => include_str!("brand/git.svg"),
        "github" => include_str!("brand/github.svg"),
        "greatlearning" => include_str!("brand/greatlearning.svg"),
        "hackerrank" => include_str!("brand/hackerrank.svg"),
        "html5" => include_str!("brand/html5.svg"),
        "instagram" => include_str!("brand/instagram.svg"),
        "javascript" => include_str!("brand/javascript.svg"),
        "langchain" => include_str!("brand/langchain.svg"),
        "langgraph" => include_str!("brand/langgraph.svg"),
        "leetcode" => include_str!("brand/leetcode.svg"),
        "linkedin" => include_str!("brand/linkedin.svg"),
        "mistralai" => include_str!("brand/mistralai.svg"),
        "linux" => include_str!("brand/linux.svg"),
        "mongodb" => include_str!("brand/mongodb.svg"),
        "mysql" => include_str!("brand/mysql.svg"),
        "nextdotjs" => include_str!("brand/nextdotjs.svg"),
        "nodedotjs" => include_str!("brand/nodedotjs.svg"),
        "numpy" => include_str!("brand/numpy.svg"),
        "opencv" => include_str!("brand/opencv.svg"),
        "pandas" => include_str!("brand/pandas.svg"),
        "postgresql" => include_str!("brand/postgresql.svg"),
        "python" => include_str!("brand/python.svg"),
        "qdrant" => include_str!("brand/qdrant.svg"),
        "react" => include_str!("brand/react.svg"),
        "redis" => include_str!("brand/redis.svg"),
        "scikitlearn" => include_str!("brand/scikitlearn.svg"),
        "sqlite" => include_str!("brand/sqlite.svg"),
        "tailwindcss" => include_str!("brand/tailwindcss.svg"),
        "tcs" => include_str!("brand/tcs.svg"),
        "tensorflow" => include_str!("brand/tensorflow.svg"),
        "typescript" => include_str!("brand/typescript.svg"),
        "webrtc" => include_str!("brand/webrtc.svg"),
        _ => return None,
    })
}

/// Render a real inline SVG icon by Lucide or brand slug.
#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    if let Some(svg) = lucide_svg(name) {
        view! { <span class="icon icon-lucide" aria-hidden="true" inner_html=svg></span> }.into_any()
    } else if let Some(svg) = brand_svg(name) {
        view! { <span class="icon icon-brand" aria-hidden="true" inner_html=svg></span> }.into_any()
    } else {
        ().into_any()
    }
}

pub fn section_icon(id: &str) -> &'static str {
    match id {
        "top" | "home" => "house",
        "about" => "user-round",
        "journey" => "clapperboard",
        "originals" => "film",
        "picks" => "star",
        "skills" => "cpu",
        "moments" => "trophy",
        "story" => "file-text",
        "contact" => "mail",
        "leetcode" => "code-xml",
        "blog" => "newspaper",
        _ => "sparkles",
    }
}

pub fn social_icon(label: &str) -> &'static str {
    match label.to_ascii_lowercase().as_str() {
        "github" => "github",
        "linkedin" => "linkedin",
        "leetcode" => "leetcode",
        "instagram" => "instagram",
        "portfolio" | "website" => "globe",
        "email" | "mail" => "mail",
        "phone" => "phone",
        _ => "link",
    }
}

pub fn category_icon(id: &str) -> &'static str {
    match id {
        "languages" => "code-xml",
        "web" => "layout-dashboard",
        "datascience" => "brain-circuit",
        "databases" => "database",
        "security" => "shield-check",
        "tools" => "wrench",
        _ => "cpu",
    }
}

pub fn interest_icon(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("system") { "network" }
    else if n.contains("ai") || n.contains("machine") { "brain-circuit" }
    else if n.contains("cloud") { "cloud" }
    else if n.contains("data") { "chart-line" }
    else if n.contains("security") { "shield-check" }
    else { "sparkles" }
}

pub fn fact_icon(label: &str) -> &'static str {
    match label {
        "Education" => "graduation-cap",
        "Current role" => "briefcase-business",
        "Primary language" => "code-xml",
        "Based in" => "map-pin",
        "GitHub" => "github",
        "Portfolio" => "globe",
        _ => "info",
    }
}

/// Brand logo for a skill name, or a suitable Lucide fallback.
pub fn skill_icon(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("django rest") || n == "drf" { "layers" }
    else if n.contains("python") { "python" }
    else if n.contains("javascript") { "javascript" }
    else if n.contains("typescript") { "typescript" }
    else if n == "sql" || n.contains("mysql") { "mysql" }
    else if n.contains("c++") { "cplusplus" }
    else if n == "c" { "c" }
    else if n.contains("fastapi") { "fastapi" }
    else if n.contains("react") { "react" }
    else if n.contains("next") { "nextdotjs" }
    else if n.contains("django") { "django" }
    else if n.contains("flask") { "flask" }
    else if n.contains("node") { "nodedotjs" }
    else if n.contains("express") { "express" }
    else if n.contains("html") { "html5" }
    else if n.contains("css") { "css" }
    else if n.contains("pandas") { "pandas" }
    else if n.contains("numpy") { "numpy" }
    else if n.contains("scikit") { "scikitlearn" }
    else if n.contains("tensorflow") { "tensorflow" }
    else if n.contains("opencv") { "opencv" }
    else if n.contains("machine learning") { "brain-circuit" }
    else if n.contains("langchain") { "langchain" }
    else if n.contains("langgraph") { "langgraph" }
    else if n.contains("qdrant") { "qdrant" }
    else if n.contains("embedding") { "workflow" }
    else if n.contains("postgres") { "postgresql" }
    else if n.contains("redis") { "redis" }
    else if n.contains("mongo") { "mongodb" }
    else if n.contains("cyber") || n.contains("security") { "shield-check" }
    else if n.contains("jwt") || n.contains("auth") { "lock-keyhole" }
    else if n.contains("seo") || n.contains("aeo") { "search" }
    else if n.contains("api testing") { "terminal" }
    else if n.contains("git") { "git" }
    else if n.contains("linux") { "linux" }
    else if n.contains("docker") { "docker" }
    else if n.contains("aws") || n.contains("amazon") { "cloud" }
    else if n.contains("rest") { "server" }
    else if n.contains("sse") || n.contains("stream") { "activity" }
    else if n.contains("ci") { "circle-check" }
    else if n.contains("tailwind") { "tailwindcss" }
    else if n.contains("firebase") { "firebase" }
    else if n.contains("sqlite") { "sqlite" }
    else if n.contains("openai") || n.contains("ai api") { "sparkles" }
    else if n.contains("mistral") { "mistralai" }
    else if n.contains("webrtc") { "webrtc" }
    else if n.contains("websocket") || n.contains("socket") { "activity" }
    else if n.contains("news") { "newspaper" }
    else if n.contains("tf-idf") { "search" }
    else if n.contains("pycaw") { "volume-2" }
    else if n.contains("face") || n.contains("mediapipe") { "eye" }
    else if n.contains("liveblocks") { "boxes" }
    else if n.contains("bootstrap") || n.contains("vercel") || n.contains("netlify") || n.contains("vite") { "code-xml" }
    else { "code-xml" }
}

/// Brand logo for a certification issuer, or a Lucide award fallback.
pub fn issuer_icon(issuer: &str) -> &'static str {
    let n = issuer.to_ascii_lowercase();
    if n.contains("tata") || n == "tcs" { "tcs" }
    else if n.contains("langchain") { "langchain" }
    else if n.contains("anthropic") { "anthropic" }
    else if n.contains("geeksforgeeks") { "geeksforgeeks" }
    else if n.contains("hackerrank") { "hackerrank" }
    else if n.contains("great learning") { "greatlearning" }
    else if n.contains("linkedin") { "linkedin" }
    else { "award" }
}
