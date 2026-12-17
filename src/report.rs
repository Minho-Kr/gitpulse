//! Full analysis bundle used for JSON output and the HTML report.

use crate::git::Commit;
use crate::heatmap::{self, Heatmap};
use crate::insights::{self, Coupling, DirOwnership, Hotspot, Scope};
use crate::stats::{self, Activity, AuthorStats, LangStats, Summary};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct Settings {
    pub depth: usize,
    pub half_life_days: f64,
    pub recent_days: i64,
    pub min_together: usize,
    pub max_files_per_commit: usize,
    pub top: usize,
    pub heatmap_end: Option<NaiveDate>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            depth: 1,
            half_life_days: 180.0,
            recent_days: 90,
            min_together: 3,
            max_files_per_commit: 30,
            top: 15,
            heatmap_end: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuthorHeatmap {
    pub author: String,
    pub heatmap: Heatmap,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub repo: String,
    pub generated: String,
    pub filter: String,
    pub summary: Summary,
    pub authors: Vec<AuthorStats>,
    pub activity: Activity,
    pub languages: Vec<LangStats>,
    pub heatmap: Heatmap,
    pub author_heatmaps: Vec<AuthorHeatmap>,
    pub repo_bus_factor: usize,
    pub ownership: Vec<DirOwnership>,
    pub hotspots: Vec<Hotspot>,
    pub coupling: Vec<Coupling>,
}

pub fn newest(commits: &[Commit]) -> i64 {
    commits.iter().map(|c| c.time).max().unwrap_or(0)
}

pub fn build(repo: &str, filter: &str, commits: &[Commit], tracked: Option<&[String]>, s: &Settings, today: NaiveDate) -> Report {
    let set: Option<HashSet<String>> = tracked.map(|t| t.iter().cloned().collect());
    let scope = Scope { tracked: set.as_ref(), now: newest(commits) };
    let end = s.heatmap_end.unwrap_or_else(|| heatmap::default_end(commits, today));
    let authors = stats::authors(commits);
    let author_heatmaps = authors
        .iter()
        .take(10)
        .map(|a| {
            let mine: Vec<Commit> = commits.iter().filter(|c| c.author == a.name).cloned().collect();
            AuthorHeatmap { author: a.name.clone(), heatmap: heatmap::build(&mine, end, 53) }
        })
        .collect();
    let mut hotspots = insights::hotspots(commits, &scope, s.recent_days);
    hotspots.truncate(s.top.max(1) * 2);
    let mut coupling = insights::coupling(commits, &scope, s.min_together, s.max_files_per_commit);
    coupling.truncate(s.top.max(1) * 2);
    Report {
        repo: repo.to_string(),
        generated: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        filter: filter.to_string(),
        summary: stats::summary(commits, tracked),
        activity: stats::activity(commits),
        languages: stats::languages(commits, tracked),
        heatmap: heatmap::build(commits, end, 53),
        author_heatmaps,
        repo_bus_factor: insights::repo_bus_factor(commits, &scope, s.half_life_days),
        ownership: insights::ownership(commits, &scope, s.depth, s.half_life_days),
        hotspots,
        coupling,
        authors,
    }
}
