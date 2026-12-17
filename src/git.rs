//! Running `git log` and parsing its `--numstat` output.

use anyhow::{bail, Context, Result};
use chrono::{DateTime, NaiveDate, NaiveDateTime};
use serde::Serialize;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileChange {
    pub path: String,
    /// Previous path when git reported a rename in this change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_path: Option<String>,
    pub added: u64,
    pub removed: u64,
    pub binary: bool,
}

impl FileChange {
    /// Lines touched; binary changes count as 1.
    pub fn lines(&self) -> u64 {
        if self.binary {
            1
        } else {
            self.added + self.removed
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Commit {
    pub hash: String,
    pub author: String,
    pub email: String,
    /// Author time, seconds since the Unix epoch.
    pub time: i64,
    /// Author's UTC offset in minutes.
    pub offset_min: i32,
    pub files: Vec<FileChange>,
}

impl Commit {
    /// Author-local date and time.
    pub fn local(&self) -> NaiveDateTime {
        DateTime::from_timestamp(self.time + self.offset_min as i64 * 60, 0)
            .map(|d| d.naive_utc())
            .unwrap_or_default()
    }
    pub fn local_date(&self) -> NaiveDate {
        self.local().date()
    }
}

/// Separators used in our `--format`: record = 0x1e, field = 0x1f.
pub const FORMAT: &str = "--format=%x1e%H%x1f%aN%x1f%aE%x1f%at%x1f%ai";

#[derive(Debug, Clone, Default)]
pub struct LogFilter {
    pub since: Option<String>,
    pub until: Option<String>,
    pub author: Option<String>,
    pub rev: Option<String>,
    pub all: bool,
    pub merges: bool,
    pub paths: Vec<String>,
}

fn git(repo: &Path) -> Command {
    let mut c = Command::new("git");
    c.arg("-C").arg(repo).args(["-c", "core.quotepath=off"]);
    c
}

/// Run `git log --numstat` with the filter and parse the result.
pub fn load_commits(repo: &Path, f: &LogFilter) -> Result<Vec<Commit>> {
    let mut c = git(repo);
    c.args(["log", "--numstat", "-M", FORMAT]);
    if !f.merges {
        c.arg("--no-merges");
    }
    if let Some(s) = &f.since {
        c.arg(format!("--since={s}"));
    }
    if let Some(s) = &f.until {
        c.arg(format!("--until={s}"));
    }
    if let Some(a) = &f.author {
        c.arg(format!("--author={a}"));
    }
    if f.all {
        c.arg("--all");
    } else if let Some(r) = &f.rev {
        c.arg(r);
    }
    c.arg("--");
    c.args(&f.paths);
    let out = c.output().context("failed to run git; is it installed and on PATH?")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        if err.contains("does not have any commits") {
            return Ok(Vec::new());
        }
        bail!("git log failed: {}", err.trim());
    }
    let mut commits = parse_log(&String::from_utf8_lossy(&out.stdout));
    follow_renames(&mut commits);
    Ok(commits)
}

/// Files in the current tree (`git ls-files`), or `None` if it cannot be read.
pub fn tracked_files(repo: &Path) -> Option<Vec<String>> {
    let out = git(repo).args(["ls-files", "-z"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// Name of the repository: top-level folder name.
pub fn repo_name(repo: &Path) -> String {
    let out = git(repo).args(["rev-parse", "--show-toplevel"]).output();
    let top = out
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| repo.display().to_string());
    Path::new(&top).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or(top)
}

/// Parse output produced with [`FORMAT`] and `--numstat`.
pub fn parse_log(text: &str) -> Vec<Commit> {
    let mut commits = Vec::new();
    for rec in text.split('\x1e') {
        let mut lines = rec.lines();
        let header = match lines.next() {
            Some(h) if !h.trim().is_empty() => h,
            _ => continue,
        };
        let f: Vec<&str> = header.split('\x1f').collect();
        if f.len() < 5 {
            continue;
        }
        let time: i64 = match f[3].trim().parse() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let mut c = Commit {
            hash: f[0].to_string(),
            author: f[1].to_string(),
            email: f[2].to_string(),
            time,
            offset_min: parse_offset(f[4]),
            files: Vec::new(),
        };
        for l in lines {
            if let Some(fc) = parse_numstat(l) {
                c.files.push(fc);
            }
        }
        commits.push(c);
    }
    commits
}

/// "+0900" at the end of an ISO-like date → 540 minutes.
pub fn parse_offset(iso: &str) -> i32 {
    let tz = iso.trim().rsplit(' ').next().unwrap_or("");
    if tz.len() != 5 {
        return 0;
    }
    let sign = match &tz[..1] {
        "+" => 1,
        "-" => -1,
        _ => return 0,
    };
    let h: i32 = tz[1..3].parse().unwrap_or(0);
    let m: i32 = tz[3..5].parse().unwrap_or(0);
    sign * (h * 60 + m)
}

/// One `added<TAB>removed<TAB>path` line.
pub fn parse_numstat(line: &str) -> Option<FileChange> {
    let mut it = line.splitn(3, '\t');
    let a = it.next()?;
    let r = it.next()?;
    let p = it.next()?;
    let binary = a == "-" && r == "-";
    let added = if binary { 0 } else { a.parse().ok()? };
    let removed = if binary { 0 } else { r.parse().ok()? };
    let p = unquote(p);
    let (old, new) = split_rename(p);
    Some(FileChange { path: new, old_path: old, added, removed, binary })
}

/// Rewrite older paths to the name each file has now, using the renames seen in the log.
/// `commits` must be newest first (git log order).
pub fn follow_renames(commits: &mut [Commit]) {
    let mut map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for c in commits.iter_mut() {
        for f in &mut c.files {
            if let Some(cur) = map.get(&f.path) {
                f.path = cur.clone();
            }
            if let Some(old) = &f.old_path {
                if old != &f.path {
                    map.insert(old.clone(), f.path.clone());
                }
            }
        }
    }
}

fn unquote(p: &str) -> &str {
    p.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(p)
}

/// Split rename notation into (old path, new path); plain paths give (None, path).
pub fn split_rename(p: &str) -> (Option<String>, String) {
    let new = rename_target(p);
    if new == p {
        return (None, new);
    }
    let old = if let (Some(open), Some(close)) = (p.find('{'), p.rfind('}')) {
        let inner = &p[open + 1..close];
        let o = inner.split(" => ").next().unwrap_or("");
        format!("{}{}{}", &p[..open], o, &p[close + 1..]).replace("//", "/").trim_start_matches('/').to_string()
    } else {
        p.split(" => ").next().unwrap_or("").to_string()
    };
    (Some(old), new)
}

/// Resolve rename notation to the new path:
/// `src/{old => new}/a.rs` → `src/new/a.rs`, `a.rs => b.rs` → `b.rs`.
pub fn rename_target(p: &str) -> String {
    if let (Some(open), Some(close)) = (p.find('{'), p.rfind('}')) {
        if open < close {
            let inner = &p[open + 1..close];
            if let Some(idx) = inner.find(" => ") {
                let new = &inner[idx + 4..];
                let joined = format!("{}{}{}", &p[..open], new, &p[close + 1..]);
                return joined.replace("//", "/").trim_start_matches('/').to_string();
            }
        }
    }
    match p.find(" => ") {
        Some(idx) => p[idx + 4..].to_string(),
        None => p.to_string(),
    }
}
