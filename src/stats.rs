//! Summary, per-author, activity and language statistics.

use crate::git::Commit;
use chrono::{Datelike, Timelike};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub commits: usize,
    pub authors: usize,
    pub first_commit: Option<i64>,
    pub last_commit: Option<i64>,
    pub active_days: usize,
    pub files_touched: usize,
    pub files_now: Option<usize>,
    pub added: u64,
    pub removed: u64,
}

pub fn summary(commits: &[Commit], tracked: Option<&[String]>) -> Summary {
    let authors: HashSet<&str> = commits.iter().map(|c| c.author.as_str()).collect();
    let days: HashSet<_> = commits.iter().map(|c| c.local_date()).collect();
    let files: HashSet<&str> = commits.iter().flat_map(|c| c.files.iter().map(|f| f.path.as_str())).collect();
    Summary {
        commits: commits.len(),
        authors: authors.len(),
        first_commit: commits.iter().map(|c| c.time).min(),
        last_commit: commits.iter().map(|c| c.time).max(),
        active_days: days.len(),
        files_touched: files.len(),
        files_now: tracked.map(|t| t.len()),
        added: commits.iter().flat_map(|c| &c.files).map(|f| f.added).sum(),
        removed: commits.iter().flat_map(|c| &c.files).map(|f| f.removed).sum(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthorStats {
    pub name: String,
    pub email: String,
    pub commits: usize,
    pub added: u64,
    pub removed: u64,
    pub files: usize,
    pub first: i64,
    pub last: i64,
    pub active_days: usize,
}

/// Per-author table, most commits first.
pub fn authors(commits: &[Commit]) -> Vec<AuthorStats> {
    struct Acc<'a> {
        s: AuthorStats,
        files: HashSet<&'a str>,
        days: HashSet<chrono::NaiveDate>,
    }
    let mut m: HashMap<&str, Acc> = HashMap::new();
    for c in commits {
        let a = m.entry(c.author.as_str()).or_insert_with(|| Acc {
            s: AuthorStats {
                name: c.author.clone(),
                email: c.email.clone(),
                commits: 0,
                added: 0,
                removed: 0,
                files: 0,
                first: c.time,
                last: c.time,
                active_days: 0,
            },
            files: HashSet::new(),
            days: HashSet::new(),
        });
        a.s.commits += 1;
        a.s.first = a.s.first.min(c.time);
        a.s.last = a.s.last.max(c.time);
        a.days.insert(c.local_date());
        for f in &c.files {
            a.s.added += f.added;
            a.s.removed += f.removed;
            a.files.insert(&f.path);
        }
    }
    let mut v: Vec<AuthorStats> = m
        .into_values()
        .map(|mut a| {
            a.s.files = a.files.len();
            a.s.active_days = a.days.len();
            a.s
        })
        .collect();
    v.sort_by(|a, b| b.commits.cmp(&a.commits).then((b.added + b.removed).cmp(&(a.added + a.removed))).then(a.name.cmp(&b.name)));
    v
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Activity {
    /// Commits per weekday, Monday first.
    pub weekday: [u32; 7],
    /// Commits per hour of day (author-local).
    pub hour: [u32; 24],
    /// weekday x hour matrix.
    pub grid: [[u32; 24]; 7],
}

pub fn activity(commits: &[Commit]) -> Activity {
    let mut a = Activity { weekday: [0; 7], hour: [0; 24], grid: [[0; 24]; 7] };
    for c in commits {
        let t = c.local();
        let d = t.weekday().num_days_from_monday() as usize;
        let h = t.hour() as usize;
        a.weekday[d] += 1;
        a.hour[h] += 1;
        a.grid[d][h] += 1;
    }
    a
}

#[derive(Debug, Clone, Serialize)]
pub struct LangStats {
    pub language: String,
    /// Files of this language in the current tree.
    pub files: usize,
    /// Lines added + removed in the analyzed history.
    pub churn: u64,
}

/// Language name for a path, from its extension or file name.
pub fn language_of(path: &str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name {
        "Makefile" | "makefile" | "GNUmakefile" => return "Makefile",
        "Dockerfile" => return "Dockerfile",
        "CMakeLists.txt" => return "CMake",
        _ => {}
    }
    let ext = match name.rsplit_once('.') {
        Some((stem, e)) if !stem.is_empty() => e.to_ascii_lowercase(),
        _ => return "Other",
    };
    match ext.as_str() {
        "rs" => "Rust",
        "py" | "pyi" => "Python",
        "js" | "mjs" | "cjs" | "jsx" => "JavaScript",
        "ts" | "tsx" | "mts" | "cts" => "TypeScript",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "c" | "h" => "C",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => "C++",
        "cs" => "C#",
        "swift" => "Swift",
        "m" | "mm" => "Objective-C",
        "rb" => "Ruby",
        "php" => "PHP",
        "scala" => "Scala",
        "dart" => "Dart",
        "lua" => "Lua",
        "r" => "R",
        "jl" => "Julia",
        "ex" | "exs" => "Elixir",
        "erl" => "Erlang",
        "hs" => "Haskell",
        "zig" => "Zig",
        "sh" | "bash" | "zsh" | "fish" => "Shell",
        "ps1" => "PowerShell",
        "sql" => "SQL",
        "html" | "htm" => "HTML",
        "css" | "scss" | "sass" | "less" => "CSS",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "md" | "markdown" | "rst" | "adoc" => "Markdown",
        "json" => "JSON",
        "yml" | "yaml" => "YAML",
        "toml" => "TOML",
        "xml" => "XML",
        "proto" => "Protobuf",
        "txt" => "Text",
        "lock" => "Lockfile",
        "csv" | "tsv" => "CSV",
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "ico" | "webp" => "Image",
        _ => "Other",
    }
}

/// Languages ordered by current file count, then churn.
pub fn languages(commits: &[Commit], tracked: Option<&[String]>) -> Vec<LangStats> {
    let mut m: BTreeMap<&'static str, (usize, u64)> = BTreeMap::new();
    if let Some(t) = tracked {
        for p in t {
            m.entry(language_of(p)).or_default().0 += 1;
        }
    }
    for c in commits {
        for f in &c.files {
            m.entry(language_of(&f.path)).or_default().1 += f.added + f.removed;
        }
    }
    let mut v: Vec<LangStats> =
        m.into_iter().map(|(l, (files, churn))| LangStats { language: l.to_string(), files, churn }).collect();
    v.sort_by(|a, b| b.files.cmp(&a.files).then(b.churn.cmp(&a.churn)).then(a.language.cmp(&b.language)));
    v
}

pub fn fmt_date(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// "3 years, 2 months" style span between two timestamps.
pub fn fmt_span(from: i64, to: i64) -> String {
    let days = ((to - from).max(0) / 86400) as f64;
    if days < 1.0 {
        "less than a day".into()
    } else if days < 60.0 {
        format!("{} days", days as i64)
    } else if days < 730.0 {
        format!("{:.0} months", days / 30.44)
    } else {
        format!("{:.1} years", days / 365.25)
    }
}
