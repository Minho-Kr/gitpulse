//! Ownership / bus factor per directory, churn hotspots and change coupling.

use crate::git::Commit;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize)]
pub struct OwnerShare {
    pub author: String,
    /// Share of the directory's weighted changes, 0..1.
    pub share: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirOwnership {
    pub dir: String,
    /// Sum of recency-weighted lines changed.
    pub weight: f64,
    pub commits: usize,
    pub authors: usize,
    /// Owners, largest share first.
    pub owners: Vec<OwnerShare>,
    /// Minimum number of authors that together cover at least 50% of the changes.
    pub bus_factor: usize,
    /// Only one author ever changed this directory (in the analyzed range).
    pub single_owner: bool,
}

impl DirOwnership {
    pub fn risky(&self) -> bool {
        self.bus_factor <= 1
    }
}

/// Directory key of a path truncated to `depth` components ("(root)" for top-level files).
pub fn dir_key(path: &str, depth: usize) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() <= 1 || depth == 0 {
        return "(root)".into();
    }
    let n = (parts.len() - 1).min(depth);
    parts[..n].join("/")
}

/// Recency weight: halves every `half_life_days` before `now`.
pub fn recency(time: i64, now: i64, half_life_days: f64) -> f64 {
    let age = ((now - time).max(0) as f64) / 86400.0;
    if half_life_days <= 0.0 {
        1.0
    } else {
        0.5f64.powf(age / half_life_days)
    }
}

/// Minimum number of shares (sorted descending) whose sum reaches `target`.
pub fn bus_factor(shares_desc: &[f64], target: f64) -> usize {
    let mut acc = 0.0;
    for (i, s) in shares_desc.iter().enumerate() {
        acc += s;
        if acc + 1e-9 >= target {
            return i + 1;
        }
    }
    shares_desc.len()
}

pub struct Scope<'a> {
    /// Only count paths that still exist (None = everything).
    pub tracked: Option<&'a HashSet<String>>,
    /// Reference time for recency (usually the newest commit).
    pub now: i64,
}

impl Scope<'_> {
    fn keep(&self, p: &str) -> bool {
        self.tracked.map(|t| t.contains(p)).unwrap_or(true)
    }
}

pub fn ownership(commits: &[Commit], scope: &Scope, depth: usize, half_life_days: f64) -> Vec<DirOwnership> {
    struct Acc {
        weight: f64,
        commits: HashSet<usize>,
        by_author: HashMap<String, f64>,
    }
    let mut dirs: HashMap<String, Acc> = HashMap::new();
    for (ci, c) in commits.iter().enumerate() {
        let r = recency(c.time, scope.now, half_life_days);
        for f in &c.files {
            if !scope.keep(&f.path) {
                continue;
            }
            let w = f.lines().max(1) as f64 * r;
            let a = dirs
                .entry(dir_key(&f.path, depth))
                .or_insert_with(|| Acc { weight: 0.0, commits: HashSet::new(), by_author: HashMap::new() });
            a.weight += w;
            a.commits.insert(ci);
            *a.by_author.entry(c.author.clone()).or_default() += w;
        }
    }
    let mut out: Vec<DirOwnership> = dirs
        .into_iter()
        .map(|(dir, a)| {
            let total = a.weight.max(f64::MIN_POSITIVE);
            let mut owners: Vec<OwnerShare> =
                a.by_author.into_iter().map(|(author, w)| OwnerShare { author, share: w / total }).collect();
            owners.sort_by(|x, y| y.share.total_cmp(&x.share).then(x.author.cmp(&y.author)));
            let shares: Vec<f64> = owners.iter().map(|o| o.share).collect();
            DirOwnership {
                dir,
                weight: a.weight,
                commits: a.commits.len(),
                authors: owners.len(),
                bus_factor: bus_factor(&shares, 0.5),
                single_owner: owners.len() == 1,
                owners,
            }
        })
        .collect();
    out.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.dir.cmp(&b.dir)));
    out
}

/// Bus factor of the whole repository (same weighting).
pub fn repo_bus_factor(commits: &[Commit], scope: &Scope, half_life_days: f64) -> usize {
    let mut by: HashMap<&str, f64> = HashMap::new();
    for c in commits {
        let r = recency(c.time, scope.now, half_life_days);
        let w: f64 = c.files.iter().filter(|f| scope.keep(&f.path)).map(|f| f.lines().max(1) as f64 * r).sum();
        *by.entry(&c.author).or_default() += w;
    }
    let total: f64 = by.values().sum();
    if total <= 0.0 {
        return 0;
    }
    let mut shares: Vec<f64> = by.values().map(|w| w / total).collect();
    shares.sort_by(|a, b| b.total_cmp(a));
    bus_factor(&shares, 0.5)
}

#[derive(Debug, Clone, Serialize)]
pub struct Hotspot {
    pub path: String,
    /// Commits touching the file.
    pub changes: usize,
    /// Commits touching it within the recent window.
    pub recent: usize,
    pub churn: u64,
    pub authors: usize,
    /// changes x (recent + 1)
    pub score: u64,
}

pub fn hotspots(commits: &[Commit], scope: &Scope, recent_days: i64) -> Vec<Hotspot> {
    struct Acc {
        changes: usize,
        recent: usize,
        churn: u64,
        authors: HashSet<String>,
    }
    let cutoff = scope.now - recent_days * 86400;
    let mut m: HashMap<&str, Acc> = HashMap::new();
    for c in commits {
        for f in &c.files {
            if !scope.keep(&f.path) {
                continue;
            }
            let a = m.entry(&f.path).or_insert_with(|| Acc { changes: 0, recent: 0, churn: 0, authors: HashSet::new() });
            a.changes += 1;
            if c.time >= cutoff {
                a.recent += 1;
            }
            a.churn += f.added + f.removed;
            a.authors.insert(c.author.clone());
        }
    }
    let mut v: Vec<Hotspot> = m
        .into_iter()
        .map(|(p, a)| Hotspot {
            path: p.to_string(),
            changes: a.changes,
            recent: a.recent,
            churn: a.churn,
            authors: a.authors.len(),
            score: (a.changes * (a.recent + 1)) as u64,
        })
        .collect();
    v.sort_by(|a, b| b.score.cmp(&a.score).then(b.churn.cmp(&a.churn)).then(a.path.cmp(&b.path)));
    v
}

#[derive(Debug, Clone, Serialize)]
pub struct Coupling {
    pub a: String,
    pub b: String,
    /// Commits that changed both files.
    pub together: usize,
    /// together / average(changes of a, changes of b), 0..1.
    pub degree: f64,
}

/// File pairs that change together. Commits touching more than `max_files` files are ignored.
pub fn coupling(commits: &[Commit], scope: &Scope, min_together: usize, max_files: usize) -> Vec<Coupling> {
    let mut changes: HashMap<&str, usize> = HashMap::new();
    let mut pairs: HashMap<(&str, &str), usize> = HashMap::new();
    for c in commits {
        let mut files: Vec<&str> = c.files.iter().map(|f| f.path.as_str()).filter(|p| scope.keep(p)).collect();
        files.sort_unstable();
        files.dedup();
        for f in &files {
            *changes.entry(f).or_default() += 1;
        }
        if files.len() < 2 || files.len() > max_files {
            continue;
        }
        for i in 0..files.len() {
            for j in i + 1..files.len() {
                *pairs.entry((files[i], files[j])).or_default() += 1;
            }
        }
    }
    let mut v: Vec<Coupling> = pairs
        .into_iter()
        .filter(|(_, n)| *n >= min_together)
        .map(|((a, b), n)| {
            let avg = (changes[a] + changes[b]) as f64 / 2.0;
            Coupling { a: a.to_string(), b: b.to_string(), together: n, degree: n as f64 / avg }
        })
        .collect();
    v.sort_by(|x, y| y.degree.total_cmp(&x.degree).then(y.together.cmp(&x.together)).then(x.a.cmp(&y.a)).then(x.b.cmp(&y.b)));
    v
}
