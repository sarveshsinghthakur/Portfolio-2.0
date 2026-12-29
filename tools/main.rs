//! LeetCode snapshot updater for the portfolio.
//!
//! Run from the repository root:
//!   cargo run --manifest-path tools/Cargo.toml
//!
//! Queries the public LeetCode GraphQL profile for `LEETCODE_USERNAME`
//! (default `sarvesh8882589477`) and writes `src/data/leetcode.json`.
//! The optional `focusTags` array from the existing file is preserved.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const DEFAULT_USERNAME: &str = "sarvesh8882589477";
const DEFAULT_OUTPUT: &str = "src/data/leetcode.json";

const QUERY: &str = r#"
query userProfile($username: String!) {
  matchedUser(username: $username) {
    username
    profile {
      realName
      ranking
      userAvatar
      aboutMe
      school
      countryName
    }
    submitStatsGlobal {
      acSubmissionNum {
        difficulty
        count
        submissions
      }
    }
    badges {
      displayName
      creationDate
    }
    languageProblemCount {
      languageName
      problemsSolved
    }
    tagProblemCounts {
      advanced {
        tagName
        problemsSolved
      }
      intermediate {
        tagName
        problemsSolved
      }
      fundamental {
        tagName
        problemsSolved
      }
    }
  }
}
"#;

#[derive(Deserialize)]
struct GqlResponse {
    data: Option<GqlData>,
    errors: Option<Vec<GqlError>>,
}

#[derive(Deserialize)]
struct GqlError {
    message: Option<String>,
}

#[derive(Deserialize)]
struct GqlData {
    #[serde(rename = "matchedUser")]
    matched_user: Option<MatchedUser>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MatchedUser {
    #[serde(default)]
    username: String,
    profile: Option<Profile>,
    submit_stats_global: Option<SubmitStats>,
    #[serde(default)]
    badges: Vec<Badge>,
    #[serde(default)]
    language_problem_count: Vec<LanguageCount>,
    tag_problem_counts: Option<TagCounts>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Profile {
    real_name: Option<String>,
    ranking: Option<i64>,
    user_avatar: Option<String>,
    about_me: Option<String>,
    school: Option<String>,
    country_name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitStats {
    #[serde(default)]
    ac_submission_num: Vec<DifficultyStat>,
}

#[derive(Deserialize)]
struct DifficultyStat {
    #[serde(default)]
    difficulty: String,
    count: Option<i64>,
    #[serde(default)]
    submissions: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Badge {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    creation_date: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LanguageCount {
    #[serde(default)]
    language_name: String,
    #[serde(default)]
    problems_solved: i64,
}

#[derive(Deserialize)]
struct TagCounts {
    #[serde(default)]
    advanced: Vec<TagCount>,
    #[serde(default)]
    intermediate: Vec<TagCount>,
    #[serde(default)]
    fundamental: Vec<TagCount>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TagCount {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    problems_solved: i64,
}

#[derive(Serialize, Deserialize, Clone)]
struct Language {
    name: String,
    solved: i64,
}

#[derive(Serialize, Deserialize, Clone)]
struct Topic {
    name: String,
    solved: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    username: String,
    name: String,
    ranking: String,
    solved: i64,
    total_submissions: i64,
    easy: i64,
    medium: i64,
    hard: i64,
    total_badges: usize,
    current_badge: String,
    avatar: String,
    about: String,
    school: String,
    country: String,
    languages: Vec<Language>,
    strong_topics: Vec<Topic>,
    last_synced_iso: String,
    last_synced_label: String,
    focus_tags: Vec<String>,
}

fn trimmed(value: &Option<String>) -> String {
    value.as_deref().map(str::trim).unwrap_or("").to_string()
}

fn with_commas(value: i64) -> String {
    let raw = value.to_string();
    let mut out = String::new();
    for (index, ch) in raw.chars().enumerate() {
        if index > 0 && (raw.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn difficulty(stats: &[DifficultyStat], name: &str) -> (i64, i64) {
    stats
        .iter()
        .find(|item| item.difficulty == name)
        .map(|item| (item.count.unwrap_or(0), item.submissions))
        .unwrap_or((0, 0))
}

fn load_focus_tags(output: &PathBuf) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(output) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    value
        .get("focusTags")
        .and_then(|tags| tags.as_array())
        .map(|tags| {
            tags.iter()
                .filter_map(|tag| tag.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn run() -> Result<(), String> {
    let username =
        std::env::var("LEETCODE_USERNAME").unwrap_or_else(|_| DEFAULT_USERNAME.to_string());
    let output = PathBuf::from(
        std::env::var("LEETCODE_OUTPUT").unwrap_or_else(|_| DEFAULT_OUTPUT.to_string()),
    );

    let response = ureq::post("https://leetcode.com/graphql/")
        .set("content-type", "application/json")
        .set("accept", "application/json")
        .send_json(json!({
            "query": QUERY,
            "variables": { "username": username },
        }))
        .map_err(|error| format!("LeetCode request failed: {error}"))?;

    let payload: GqlResponse = response
        .into_json()
        .map_err(|error| format!("Could not parse LeetCode response: {error}"))?;

    if let Some(errors) = &payload.errors {
        if !errors.is_empty() {
            let messages: Vec<&str> = errors
                .iter()
                .filter_map(|error| error.message.as_deref())
                .collect();
            return Err(format!("LeetCode returned errors: {}", messages.join("; ")));
        }
    }

    let user = payload
        .data
        .and_then(|data| data.matched_user)
        .ok_or_else(|| format!("LeetCode user \"{username}\" was not found."))?;

    let profile = user.profile.unwrap_or_default();
    let stats = user
        .submit_stats_global
        .map(|stats| stats.ac_submission_num)
        .unwrap_or_default();

    let (solved, total_submissions) = difficulty(&stats, "All");
    let (easy, _) = difficulty(&stats, "Easy");
    let (medium, _) = difficulty(&stats, "Medium");
    let (hard, _) = difficulty(&stats, "Hard");

    let mut languages: Vec<Language> = user
        .language_problem_count
        .iter()
        .filter(|item| item.problems_solved > 0)
        .map(|item| Language {
            name: item.language_name.clone(),
            solved: item.problems_solved,
        })
        .collect();
    languages.sort_by(|a, b| b.solved.cmp(&a.solved));
    languages.truncate(4);

    let mut topics: Vec<Topic> = Vec::new();
    if let Some(counts) = &user.tag_problem_counts {
        for list in [&counts.advanced, &counts.intermediate, &counts.fundamental] {
            for item in list {
                if item.problems_solved > 0 {
                    topics.push(Topic {
                        name: item.tag_name.clone(),
                        solved: item.problems_solved,
                    });
                }
            }
        }
    }
    topics.sort_by(|a, b| b.solved.cmp(&a.solved));
    topics.truncate(5);

    let mut badges = user.badges;
    badges.sort_by(|a, b| {
        let left: i64 = a.creation_date.parse().unwrap_or(0);
        let right: i64 = b.creation_date.parse().unwrap_or(0);
        right.cmp(&left)
    });

    let now: DateTime<Utc> = Utc::now();
    let name = {
        let real = trimmed(&profile.real_name);
        if real.is_empty() {
            user.username.clone()
        } else {
            real
        }
    };

    let snapshot = Snapshot {
        username: user.username.clone(),
        name,
        ranking: with_commas(profile.ranking.unwrap_or(0)),
        solved,
        total_submissions,
        easy,
        medium,
        hard,
        total_badges: badges.len(),
        current_badge: badges
            .first()
            .map(|badge| badge.display_name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "No badge yet".to_string()),
        avatar: profile.user_avatar.unwrap_or_default(),
        about: trimmed(&profile.about_me),
        school: trimmed(&profile.school),
        country: trimmed(&profile.country_name),
        languages,
        strong_topics: topics,
        last_synced_iso: now.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
        last_synced_label: format!(
            "Auto-synced from LeetCode - {} UTC",
            now.format("%b %-d, %Y, %-I:%M %p")
        ),
        focus_tags: load_focus_tags(&output),
    };

    let mut text = serde_json::to_string_pretty(&snapshot)
        .map_err(|error| format!("Could not serialize snapshot: {error}"))?;
    text.push('\n');
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    }
    fs::write(&output, text)
        .map_err(|error| format!("Could not write {}: {error}", output.display()))?;

    println!(
        "LeetCode snapshot updated for {} -> {}",
        user.username,
        output.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
