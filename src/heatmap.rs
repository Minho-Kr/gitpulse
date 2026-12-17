//! GitHub-style contribution calendar (53 weeks x 7 days).

use crate::git::Commit;
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct Heatmap {
    /// Sunday that starts the first column.
    pub start: NaiveDate,
    /// Last day shown (inclusive).
    pub end: NaiveDate,
    /// weeks[w][d]: commits on that day; d = 0 is Sunday.
    pub weeks: Vec<[u32; 7]>,
    /// Upper bounds of levels 1..3; anything above the last is level 4.
    pub thresholds: [u32; 3],
    pub total: u32,
    pub max: u32,
    pub longest_streak: u32,
    pub current_streak: u32,
    pub busiest_day: Option<(NaiveDate, u32)>,
}

impl Heatmap {
    pub fn date(&self, w: usize, d: usize) -> NaiveDate {
        self.start + Duration::days((w * 7 + d) as i64)
    }
    pub fn in_range(&self, w: usize, d: usize) -> bool {
        self.date(w, d) <= self.end
    }
    /// Intensity level 0..=4 for a count.
    pub fn level(&self, n: u32) -> u8 {
        if n == 0 {
            0
        } else if n <= self.thresholds[0] {
            1
        } else if n <= self.thresholds[1] {
            2
        } else if n <= self.thresholds[2] {
            3
        } else {
            4
        }
    }
}

/// Pick the end day: today, unless the newest commit is older than the window.
pub fn default_end(commits: &[Commit], today: NaiveDate) -> NaiveDate {
    let last = commits.iter().map(|c| c.local_date()).max();
    match last {
        Some(d) if d < today - Duration::days(364) => d,
        _ => today,
    }
}

pub fn build(commits: &[Commit], end: NaiveDate, weeks: usize) -> Heatmap {
    let weeks = weeks.max(1);
    let start = end - Duration::days(end.weekday().num_days_from_sunday() as i64 + 7 * (weeks as i64 - 1));
    let mut per_day: HashMap<NaiveDate, u32> = HashMap::new();
    for c in commits {
        let d = c.local_date();
        if d >= start && d <= end {
            *per_day.entry(d).or_default() += 1;
        }
    }
    let mut grid = vec![[0u32; 7]; weeks];
    for (d, n) in &per_day {
        let idx = (*d - start).num_days() as usize;
        grid[idx / 7][idx % 7] = *n;
    }
    let mut nz: Vec<u32> = per_day.values().cloned().filter(|n| *n > 0).collect();
    nz.sort_unstable();
    let q = |f: f64| -> u32 {
        if nz.is_empty() {
            0
        } else {
            nz[((nz.len() - 1) as f64 * f).round() as usize]
        }
    };
    let mut thresholds = [q(0.25), q(0.5), q(0.75)];
    // keep levels strictly increasing so small counts spread across the palette
    for i in 1..3 {
        if thresholds[i] < thresholds[i - 1] {
            thresholds[i] = thresholds[i - 1];
        }
    }
    let total = per_day.values().sum();
    let max = nz.last().cloned().unwrap_or(0);
    // streaks
    let mut longest = 0;
    let mut run = 0;
    let mut d = start;
    while d <= end {
        if per_day.get(&d).copied().unwrap_or(0) > 0 {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
        d += Duration::days(1);
    }
    let mut current = 0;
    let mut d = end;
    // today without commits yet does not break the streak
    if per_day.get(&d).copied().unwrap_or(0) == 0 {
        d -= Duration::days(1);
    }
    while d >= start && per_day.get(&d).copied().unwrap_or(0) > 0 {
        current += 1;
        d -= Duration::days(1);
    }
    let busiest = per_day.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(d, n)| (*d, *n));
    Heatmap {
        start,
        end,
        weeks: grid,
        thresholds,
        total,
        max,
        longest_streak: longest,
        current_streak: current,
        busiest_day: busiest,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    None,
    Ansi256,
    Truecolor,
}

pub const RGB: [(u8, u8, u8); 5] = [(45, 51, 59), (14, 68, 41), (0, 109, 50), (38, 166, 65), (57, 211, 83)];
const C256: [u8; 5] = [236, 22, 28, 34, 46];
const PLAIN: [&str; 5] = ["·", "░", "▒", "▓", "█"];

pub fn cell(level: u8, mode: ColorMode) -> String {
    let l = level.min(4) as usize;
    match mode {
        ColorMode::None => PLAIN[l].to_string(),
        ColorMode::Ansi256 => format!("\x1b[38;5;{}m■\x1b[0m", C256[l]),
        ColorMode::Truecolor => {
            let (r, g, b) = RGB[l];
            format!("\x1b[38;2;{r};{g};{b}m■\x1b[0m")
        }
    }
}

/// Render the calendar for a terminal (about 110 columns wide).
pub fn render(h: &Heatmap, mode: ColorMode) -> String {
    let mut out = String::new();
    // month labels
    let width = 4 + h.weeks.len() * 2;
    let mut labels = vec![' '; width + 4];
    let mut last_end = 0;
    for w in 0..h.weeks.len() {
        let first = h.date(w, 0);
        let show = if w == 0 { first.day() <= 7 } else { (0..7).any(|d| h.date(w, d).day() == 1) };
        if show {
            let m = (0..7).map(|d| h.date(w, d)).find(|d| d.day() == 1).unwrap_or(first);
            let name = m.format("%b").to_string();
            let col = 4 + w * 2;
            if col >= last_end {
                for (i, ch) in name.chars().enumerate() {
                    if col + i < labels.len() {
                        labels[col + i] = ch;
                    }
                }
                last_end = col + name.len() + 1;
            }
        }
    }
    out.push_str(labels.iter().collect::<String>().trim_end());
    out.push('\n');
    let names = ["", "Mon", "", "Wed", "", "Fri", ""];
    for (d, name) in names.iter().enumerate() {
        out.push_str(&format!("{name:<4}"));
        for w in 0..h.weeks.len() {
            if h.in_range(w, d) {
                out.push_str(&cell(h.level(h.weeks[w][d]), mode));
                out.push(' ');
            } else {
                out.push_str("  ");
            }
        }
        out.push('\n');
    }
    let legend: String = (0..5).map(|l| cell(l, mode) + " ").collect();
    out.push_str(&format!("{:<4}Less {legend}More\n", ""));
    out
}
