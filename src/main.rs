use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use gitpulse::git::{load_commits, repo_name, tracked_files, Commit, LogFilter};
use gitpulse::heatmap::{self, ColorMode};
use gitpulse::insights::{self, Scope};
use gitpulse::report::{self, newest, Settings};
use gitpulse::stats::{self, fmt_date, fmt_span};
use std::collections::HashSet;
use std::io::IsTerminal;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "gitpulse", version, about = "Git repository insights: heatmap, ownership & bus factor, hotspots, HTML report")]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
    #[command(flatten)]
    g: Global,
}

#[derive(Args, Clone)]
struct Global {
    /// Repository path
    #[arg(short = 'C', long = "repo", global = true, default_value = ".")]
    repo: PathBuf,
    /// Only commits after this date (anything git accepts: 2026-01-01, "3 months ago")
    #[arg(long, global = true)]
    since: Option<String>,
    /// Only commits before this date
    #[arg(long, global = true)]
    until: Option<String>,
    /// Only commits by authors matching this pattern (git --author)
    #[arg(long, global = true)]
    author: Option<String>,
    /// Revision or branch to analyze (default HEAD)
    #[arg(long, global = true)]
    rev: Option<String>,
    /// Analyze all refs
    #[arg(long, global = true)]
    all: bool,
    /// Include merge commits
    #[arg(long, global = true)]
    merges: bool,
    /// Output JSON
    #[arg(long, global = true)]
    json: bool,
    /// Disable colors
    #[arg(long, global = true)]
    no_color: bool,
    /// Limit to these paths (after --)
    #[arg(last = true, global = true)]
    paths: Vec<String>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Overview: summary, top authors, languages and heatmap (default)
    Summary,
    /// Per-author table
    Authors,
    /// Commits by weekday and hour
    Activity,
    /// GitHub-style contribution calendar (use --author for one person)
    Heatmap {
        /// Number of weeks
        #[arg(long, default_value_t = 53)]
        weeks: usize,
        /// Last day shown (YYYY-MM-DD); default today
        #[arg(long)]
        end: Option<String>,
    },
    /// Ownership and bus factor per directory
    Owners {
        /// Directory depth to group by
        #[arg(short = 'd', long, default_value_t = 1)]
        depth: usize,
        /// Recency half-life in days for weighting changes
        #[arg(long, default_value_t = 180.0)]
        half_life: f64,
        /// Show only directories with bus factor 1
        #[arg(long)]
        risky: bool,
    },
    /// Churn hotspots and files that change together
    Hotspots {
        #[arg(short = 'n', long, default_value_t = 15)]
        top: usize,
        /// Window for "recent" changes, in days before the newest commit
        #[arg(long, default_value_t = 90)]
        recent_days: i64,
        /// Minimum shared commits for a coupling pair
        #[arg(long, default_value_t = 3)]
        min_together: usize,
    },
    /// Write a single-file HTML report with everything
    Html {
        #[arg(short = 'o', long, default_value = "gitpulse-report.html")]
        output: PathBuf,
        #[arg(short = 'd', long, default_value_t = 1)]
        depth: usize,
    },
}

struct Ctx {
    repo: String,
    commits: Vec<Commit>,
    tracked: Option<Vec<String>>,
    color: ColorMode,
    filter: String,
}

impl Ctx {
    fn paint(&self, code: &str, s: &str) -> String {
        if self.color == ColorMode::None {
            s.to_string()
        } else {
            format!("\x1b[{code}m{s}\x1b[0m")
        }
    }
}

fn color_mode(no_color: bool) -> ColorMode {
    if no_color || std::env::var_os("NO_COLOR").is_some() || !std::io::stdout().is_terminal() {
        ColorMode::None
    } else {
        match std::env::var("COLORTERM").unwrap_or_default().as_str() {
            "truecolor" | "24bit" => ColorMode::Truecolor,
            _ => ColorMode::Ansi256,
        }
    }
}

fn load(g: &Global) -> Result<Ctx> {
    let f = LogFilter {
        since: g.since.clone(),
        until: g.until.clone(),
        author: g.author.clone(),
        rev: g.rev.clone(),
        all: g.all,
        merges: g.merges,
        paths: g.paths.clone(),
    };
    let commits = load_commits(&g.repo, &f)?;
    let mut parts = Vec::new();
    if let Some(s) = &g.since {
        parts.push(format!("since {s}"));
    }
    if let Some(s) = &g.until {
        parts.push(format!("until {s}"));
    }
    if let Some(s) = &g.author {
        parts.push(format!("author ~ {s}"));
    }
    if !g.paths.is_empty() {
        parts.push(format!("paths {}", g.paths.join(" ")));
    }
    Ok(Ctx {
        repo: repo_name(&g.repo),
        commits,
        tracked: tracked_files(&g.repo),
        color: color_mode(g.no_color),
        filter: parts.join(", "),
    })
}

fn main() -> Result<()> {
    reset_sigpipe();
    let cli = Cli::parse();
    let g = cli.g.clone();
    let cx = load(&g)?;
    if cx.commits.is_empty() && !g.json {
        println!("No commits found{}.", if cx.filter.is_empty() { String::new() } else { format!(" ({})", cx.filter) });
        return Ok(());
    }
    let today = chrono::Local::now().date_naive();
    match cli.cmd.unwrap_or(Cmd::Summary) {
        Cmd::Summary => cmd_summary(&cx, g.json, today),
        Cmd::Authors => {
            let a = stats::authors(&cx.commits);
            if g.json {
                return print_json(&a);
            }
            print_authors(&cx, &a, usize::MAX);
            Ok(())
        }
        Cmd::Activity => {
            let a = stats::activity(&cx.commits);
            if g.json {
                return print_json(&a);
            }
            print_activity(&cx, &a);
            Ok(())
        }
        Cmd::Heatmap { weeks, end } => {
            let end = match end {
                Some(e) => chrono::NaiveDate::parse_from_str(&e, "%Y-%m-%d").context("--end must be YYYY-MM-DD")?,
                None => heatmap::default_end(&cx.commits, today),
            };
            let h = heatmap::build(&cx.commits, end, weeks);
            if g.json {
                return print_json(&h);
            }
            print_heatmap(&cx, &h);
            Ok(())
        }
        Cmd::Owners { depth, half_life, risky } => {
            let set: Option<HashSet<String>> = cx.tracked.as_ref().map(|t| t.iter().cloned().collect());
            let scope = Scope { tracked: set.as_ref(), now: newest(&cx.commits) };
            let mut o = insights::ownership(&cx.commits, &scope, depth, half_life);
            if risky {
                o.retain(|d| d.risky());
            }
            let bf = insights::repo_bus_factor(&cx.commits, &scope, half_life);
            if g.json {
                return print_json(&serde_json::json!({"repo_bus_factor": bf, "directories": o}));
            }
            print_owners(&cx, &o, bf, half_life);
            Ok(())
        }
        Cmd::Hotspots { top, recent_days, min_together } => {
            let set: Option<HashSet<String>> = cx.tracked.as_ref().map(|t| t.iter().cloned().collect());
            let scope = Scope { tracked: set.as_ref(), now: newest(&cx.commits) };
            let mut h = insights::hotspots(&cx.commits, &scope, recent_days);
            h.truncate(top);
            let mut c = insights::coupling(&cx.commits, &scope, min_together, 30);
            c.truncate(top);
            if g.json {
                return print_json(&serde_json::json!({"hotspots": h, "coupling": c}));
            }
            print_hotspots(&cx, &h, &c, recent_days);
            Ok(())
        }
        Cmd::Html { output, depth } => {
            let s = Settings { depth, ..Default::default() };
            let r = report::build(&cx.repo, &cx.filter, &cx.commits, cx.tracked.as_deref(), &s, today);
            std::fs::write(&output, gitpulse::html::render(&r)).with_context(|| format!("cannot write {}", output.display()))?;
            println!("wrote {} — open it in a browser", output.display());
            Ok(())
        }
    }
}

fn print_json<T: serde::Serialize>(v: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}

fn bar(frac: f64, width: usize) -> String {
    let n = (frac.clamp(0.0, 1.0) * width as f64).round() as usize;
    format!("{}{}", "█".repeat(n), "░".repeat(width - n))
}

fn cmd_summary(cx: &Ctx, json: bool, today: chrono::NaiveDate) -> Result<()> {
    if json {
        let r = report::build(&cx.repo, &cx.filter, &cx.commits, cx.tracked.as_deref(), &Settings::default(), today);
        return print_json(&r);
    }
    let s = stats::summary(&cx.commits, cx.tracked.as_deref());
    println!("{}", cx.paint("1;32", &format!("{} — git pulse", cx.repo)));
    if !cx.filter.is_empty() {
        println!("{}", cx.paint("2", &format!("filter: {}", cx.filter)));
    }
    let (a, z) = (s.first_commit.unwrap_or(0), s.last_commit.unwrap_or(0));
    let rows = [
        ("Commits", format!("{} on {} active days", s.commits, s.active_days)),
        ("Authors", s.authors.to_string()),
        ("History", format!("{} → {} ({})", fmt_date(a), fmt_date(z), fmt_span(a, z))),
        (
            "Files",
            format!("{} in tree, {} touched in history", s.files_now.map(|n| n.to_string()).unwrap_or("?".into()), s.files_touched),
        ),
        ("Lines", format!("+{} / -{} (net {:+})", s.added, s.removed, s.added as i64 - s.removed as i64)),
    ];
    for (k, v) in rows {
        println!("{} {v}", cx.paint("1", &format!("{k:>9}:")));
    }
    let langs = stats::languages(&cx.commits, cx.tracked.as_deref());
    let total: usize = langs.iter().map(|l| l.files).sum();
    if total > 0 {
        let top: Vec<String> = langs
            .iter()
            .filter(|l| l.files > 0)
            .take(6)
            .map(|l| format!("{} {:.0}%", l.language, 100.0 * l.files as f64 / total as f64))
            .collect();
        println!("{} {}", cx.paint("1", "Languages:"), top.join(", "));
    }
    println!();
    print_authors(cx, &stats::authors(&cx.commits), 5);
    println!();
    let h = heatmap::build(&cx.commits, heatmap::default_end(&cx.commits, today), 53);
    print_heatmap(cx, &h);
    Ok(())
}

fn trunc(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn trunc_left(s: &str, n: usize) -> String {
    let c = s.chars().count();
    if c <= n {
        s.to_string()
    } else {
        format!("…{}", s.chars().skip(c - n + 1).collect::<String>())
    }
}

fn print_authors(cx: &Ctx, a: &[stats::AuthorStats], limit: usize) {
    let total: usize = a.iter().map(|x| x.commits).sum();
    println!("{}", cx.paint("1", &format!("{:<24} {:>7} {:>6}  {:<16} {:>9} {:>9} {:>6}  {:<10} {:<10}", "AUTHOR", "COMMITS", "%", "", "ADDED", "REMOVED", "FILES", "FIRST", "LAST")));
    for x in a.iter().take(limit) {
        let f = x.commits as f64 / total.max(1) as f64;
        println!(
            "{:<24} {:>7} {:>5.1}%  {} {:>9} {:>9} {:>6}  {:<10} {:<10}",
            trunc(&x.name, 24),
            x.commits,
            f * 100.0,
            cx.paint("34", &bar(f, 16)),
            cx.paint("32", &format!("+{}", x.added)),
            cx.paint("31", &format!("-{}", x.removed)),
            x.files,
            fmt_date(x.first),
            fmt_date(x.last)
        );
    }
    if a.len() > limit {
        println!("{}", cx.paint("2", &format!("… and {} more (gitpulse authors)", a.len() - limit)));
    }
}

fn print_activity(cx: &Ctx, a: &stats::Activity) {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let max = a.weekday.iter().cloned().max().unwrap_or(1).max(1) as f64;
    println!("{}", cx.paint("1", "Commits by weekday"));
    for (i, d) in days.iter().enumerate() {
        println!("  {d}  {} {}", cx.paint("34", &bar(a.weekday[i] as f64 / max, 40)), a.weekday[i]);
    }
    println!("\n{}", cx.paint("1", "Commits by hour (author local time)"));
    let max = a.hour.iter().cloned().max().unwrap_or(1).max(1) as f64;
    let ticks = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut spark = String::new();
    for h in a.hour {
        let i = ((h as f64 / max) * 8.0).round() as usize;
        let t = if h > 0 && i == 0 { 1 } else { i };
        spark.push_str(&ticks[t].repeat(2));
        spark.push(' ');
    }
    println!("  {}", cx.paint("34", &spark));
    let labels: String = (0..24).map(|h| format!("{h:02} ")).collect();
    println!("  {}", cx.paint("2", &labels));
    let busiest = a.hour.iter().enumerate().max_by_key(|(_, v)| **v).map(|(h, _)| h).unwrap_or(0);
    let busiest_day = a.weekday.iter().enumerate().max_by_key(|(_, v)| **v).map(|(d, _)| d).unwrap_or(0);
    println!("\n  Busiest: {} around {:02}:00", days[busiest_day], busiest);
}

fn print_heatmap(cx: &Ctx, h: &heatmap::Heatmap) {
    let who = if cx.filter.is_empty() { String::new() } else { format!(" ({})", cx.filter) };
    let plural = if h.total == 1 { "" } else { "s" };
    println!("{}", cx.paint("1", &format!("{} commit{plural} from {} to {}{who}", h.total, h.start, h.end)));
    print!("{}", heatmap::render(h, cx.color));
    let pl = |n: u32, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let mut extra = format!("    longest streak {} · current streak {}", pl(h.longest_streak, "day"), pl(h.current_streak, "day"));
    if let Some((d, n)) = h.busiest_day {
        extra.push_str(&format!(" · busiest day {d} ({})", pl(n, "commit")));
    }
    println!("{}", cx.paint("2", &extra));
}

fn print_owners(cx: &Ctx, o: &[insights::DirOwnership], bf: usize, half_life: f64) {
    println!(
        "{}",
        cx.paint("1", &format!("Repository bus factor: {bf}  (changes weighted by lines and recency, half-life {half_life:.0} days)"))
    );
    println!();
    println!("{}", cx.paint("1", &format!("{:<30} {:<22} {:>6}  {:<34} {:>4} {:>6}", "DIRECTORY", "MAIN OWNER", "SHARE", "OTHERS", "BUS", "COMMITS")));
    for d in o {
        let main = d.owners.first();
        let others: Vec<String> = d.owners.iter().skip(1).take(2).map(|x| format!("{} {:.0}%", trunc(&x.author, 12), x.share * 100.0)).collect();
        let flag = if d.single_owner {
            cx.paint("1;31", " ⚠ single owner")
        } else if d.risky() {
            cx.paint("33", " ⚠ bus factor 1")
        } else {
            String::new()
        };
        println!(
            "{:<30} {:<22} {:>5.0}%  {:<34} {:>4} {:>6}{flag}",
            trunc_left(&d.dir, 30),
            trunc(main.map(|m| m.author.as_str()).unwrap_or(""), 22),
            main.map(|m| m.share * 100.0).unwrap_or(0.0),
            trunc(&others.join(", "), 34),
            d.bus_factor,
            d.commits
        );
    }
    let risky = o.iter().filter(|d| d.risky()).count();
    if risky > 0 {
        println!("\n{}", cx.paint("33", &format!("{risky} of {} directories depend on a single person (bus factor 1).", o.len())));
    }
}

fn print_hotspots(cx: &Ctx, h: &[insights::Hotspot], c: &[insights::Coupling], recent_days: i64) {
    println!("{}", cx.paint("1", &format!("Hotspots (score = changes × (changes in last {recent_days} days + 1))")));
    println!("{}", cx.paint("1", &format!("{:>6} {:>7} {:>6} {:>8} {:>7}  FILE", "SCORE", "CHANGES", "RECENT", "CHURN", "AUTHORS")));
    let max = h.first().map(|x| x.score).unwrap_or(1).max(1) as f64;
    for x in h {
        println!(
            "{:>6} {:>7} {:>6} {:>8} {:>7}  {} {}",
            x.score,
            x.changes,
            x.recent,
            x.churn,
            x.authors,
            cx.paint("33", &bar(x.score as f64 / max, 10)),
            x.path
        );
    }
    println!("\n{}", cx.paint("1", "Change coupling (files that usually change together)"));
    if c.is_empty() {
        println!("  none found (try --min-together 2)");
    }
    for x in c {
        println!("  {:>3.0}%  {:>3}×  {}  ⇄  {}", x.degree * 100.0, x.together, x.a, x.b);
    }
}

/// Exit quietly when stdout is closed early (e.g. piped into `head`).
#[cfg(unix)]
fn reset_sigpipe() {
    // SAFETY: restoring the default signal disposition before any output is written.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}
#[cfg(not(unix))]
fn reset_sigpipe() {}
