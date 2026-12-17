use chrono::NaiveDate;
use gitpulse::git::{follow_renames, load_commits, parse_log, parse_numstat, parse_offset, split_rename, Commit, LogFilter};
use gitpulse::heatmap;
use gitpulse::insights::{bus_factor, coupling, dir_key, hotspots, ownership, Scope};
use gitpulse::report::{self, Settings};
use gitpulse::stats::{activity, authors, language_of, summary};
use std::collections::HashSet;
use std::process::Command;

fn fixture() -> Vec<Commit> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/numstat.log")).unwrap();
    let mut c = parse_log(&text);
    follow_renames(&mut c);
    c
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

#[test]
fn parses_log_records() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/numstat.log")).unwrap();
    let c = parse_log(&text);
    assert_eq!(c.len(), 5);
    assert_eq!(c[0].author, "Alice Kim");
    assert_eq!(c[0].offset_min, 540);
    assert_eq!(c[1].offset_min, -300);
    assert_eq!(c[0].files.len(), 2);
    assert_eq!(c[0].files[0].path, "src/core/lib.rs");
    assert_eq!(c[0].files[0].old_path.as_deref(), Some("src/old/lib.rs"));
    assert!(c[0].files[1].binary);
    assert_eq!(c[0].files[1].lines(), 1);
    assert_eq!(c[4].files[2].path, "name with space.txt");
    assert_eq!(c[4].local().format("%Y-%m-%d %H:%M").to_string(), "2026-03-02 19:00");
}

#[test]
fn numstat_and_rename_notation() {
    assert_eq!(parse_offset("2026-01-01 10:00:00 +0530"), 330);
    assert_eq!(parse_offset("garbage"), 0);
    let f = parse_numstat("12\t3\tsrc/a.rs").unwrap();
    assert_eq!((f.added, f.removed, f.path.as_str()), (12, 3, "src/a.rs"));
    assert!(parse_numstat("not a numstat line").is_none());
    assert_eq!(split_rename("a.txt => b.txt"), (Some("a.txt".into()), "b.txt".into()));
    assert_eq!(split_rename("src/{ => util}/x.rs"), (Some("src/x.rs".into()), "src/util/x.rs".into()));
    assert_eq!(split_rename("{lib => src}/m.rs"), (Some("lib/m.rs".into()), "src/m.rs".into()));
    assert_eq!(split_rename("plain/path.rs"), (None, "plain/path.rs".into()));
}

#[test]
fn renames_are_followed_to_current_name() {
    let c = fixture();
    // older commits touching src/old/lib.rs now count for src/core/lib.rs
    let n = c.iter().filter(|c| c.files.iter().any(|f| f.path == "src/core/lib.rs")).count();
    assert_eq!(n, 4);
    assert!(!c.iter().any(|c| c.files.iter().any(|f| f.path == "src/old/lib.rs")));
}

#[test]
fn summary_authors_and_activity() {
    let c = fixture();
    let s = summary(&c, None);
    assert_eq!(s.commits, 5);
    assert_eq!(s.authors, 3);
    assert_eq!(s.added, 3 + 10 + 4 + 5 + 1 + 2 + 7 + 20 + 8 + 1);
    assert_eq!(s.removed, 1 + 2 + 5);
    assert_eq!(s.active_days, 5);
    let a = authors(&c);
    assert_eq!(a[0].name, "Alice Kim");
    assert_eq!(a[0].commits, 3);
    assert_eq!(a[0].active_days, 3);
    let act = activity(&c);
    assert_eq!(act.weekday.iter().sum::<u32>(), 5);
    assert_eq!(act.hour[19], 3, "Alice commits at 19:00 local");
    assert_eq!(act.hour[5], 1, "Bob at 05:00 local (UTC-5)");
    assert_eq!(act.weekday[0], 1, "one commit on Monday");
}

#[test]
fn heatmap_grid_streaks_and_levels() {
    let c = fixture();
    let h = heatmap::build(&c, d("2026-03-07"), 53);
    assert_eq!(h.weeks.len(), 53);
    assert_eq!(h.start.format("%a").to_string(), "Sun");
    assert_eq!(h.total, 5);
    assert_eq!(h.longest_streak, 5);
    assert_eq!(h.current_streak, 5, "end day without commits does not break the streak");
    // 2026-03-02 is a Monday in the last week
    assert_eq!(h.weeks[52][1], 1);
    assert!(h.in_range(52, 6), "end is a Saturday: last column is full");
    assert_eq!(h.level(0), 0);
    assert!(h.level(1) >= 1);
    let txt = heatmap::render(&h, heatmap::ColorMode::None);
    assert_eq!(txt.lines().count(), 9, "month row + 7 days + legend");
    assert!(txt.contains("Mon") && txt.contains("Mar"));
    // window older than a year: default end follows the last commit
    assert_eq!(heatmap::default_end(&c, d("2028-01-01")), d("2026-03-06"));
    assert_eq!(heatmap::default_end(&c, d("2026-04-01")), d("2026-04-01"));
}

#[test]
fn ownership_and_bus_factor() {
    assert_eq!(dir_key("src/core/lib.rs", 1), "src");
    assert_eq!(dir_key("src/core/lib.rs", 2), "src/core");
    assert_eq!(dir_key("src/core/lib.rs", 5), "src/core");
    assert_eq!(dir_key("README.md", 1), "(root)");
    assert_eq!(bus_factor(&[0.7, 0.2, 0.1], 0.5), 1);
    assert_eq!(bus_factor(&[0.3, 0.3, 0.2, 0.2], 0.5), 2);
    let c = fixture();
    let now = c.iter().map(|c| c.time).max().unwrap();
    let scope = Scope { tracked: None, now };
    let o = ownership(&c, &scope, 1, 0.0);
    let src = o.iter().find(|d| d.dir == "src").unwrap();
    // src lines: Alice 4 + 10 + 1 + 20 + 8 = 43, Bob 12 + 4 = 16
    assert_eq!(src.owners[0].author, "Alice Kim");
    assert!((src.owners[0].share - 43.0 / 59.0).abs() < 1e-9);
    assert_eq!(src.bus_factor, 1);
    assert!(!src.single_owner);
    let docs = o.iter().find(|d| d.dir == "docs").unwrap();
    assert!(docs.single_owner && docs.risky());
    // recency weighting shifts ownership towards recent work
    let recent = ownership(&c, &scope, 1, 0.5);
    let s2 = recent.iter().find(|d| d.dir == "src").unwrap();
    assert!(s2.owners.iter().find(|x| x.author == "Bob Lee").unwrap().share > 16.0 / 59.0);
}

#[test]
fn hotspots_and_coupling_respect_current_files() {
    let c = fixture();
    let now = c.iter().map(|c| c.time).max().unwrap();
    let tracked: HashSet<String> =
        ["src/core/lib.rs", "src/old/lib_test.rs", "README.md", "docs/guide.md"].iter().map(|s| s.to_string()).collect();
    let scope = Scope { tracked: Some(&tracked), now };
    let h = hotspots(&c, &scope, 2);
    assert_eq!(h[0].path, "src/core/lib.rs");
    assert_eq!(h[0].changes, 4);
    assert_eq!(h[0].recent, 3, "commits within 2 days of newest");
    assert_eq!(h[0].score, 16);
    assert!(!h.iter().any(|x| x.path == "assets/logo.png"), "deleted files are skipped");
    let cp = coupling(&c, &scope, 2, 30);
    assert_eq!(cp.len(), 1);
    assert_eq!((cp[0].a.as_str(), cp[0].b.as_str()), ("src/core/lib.rs", "src/old/lib_test.rs"));
    assert_eq!(cp[0].together, 3);
    assert!((cp[0].degree - 3.0 / 3.5).abs() < 1e-9);
}

#[test]
fn languages_and_html_report() {
    assert_eq!(language_of("src/main.rs"), "Rust");
    assert_eq!(language_of("web/App.TSX"), "TypeScript");
    assert_eq!(language_of("Makefile"), "Makefile");
    assert_eq!(language_of(".gitignore"), "Other");
    let c = fixture();
    let tracked = vec!["src/core/lib.rs".to_string(), "docs/guide.md".to_string()];
    let r = report::build("demo<repo>", "", &c, Some(&tracked), &Settings::default(), d("2026-03-07"));
    let html = gitpulse::html::render(&r);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("demo&lt;repo&gt;") && !html.contains("demo<repo>"));
    for section in ["Contributions", "Authors", "Activity", "Languages", "Ownership", "Hotspots", "Change coupling"] {
        assert!(html.contains(section), "missing {section}");
    }
    assert_eq!(html.matches("class=\"hm\"").count(), 4, "everyone + one heatmap per author");
    assert!(!html.contains("<script src"), "no external scripts");
}

#[test]
fn reads_a_real_repository() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    let dir = t.path();
    let git = |args: &[&str], name: &str, date: &str| {
        let ok = Command::new("git")
            .current_dir(dir)
            .args(["-c", &format!("user.name={name}"), "-c", "user.email=x@example.com"])
            .args(args)
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .output()
            .unwrap();
        assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    };
    git(&["init", "-q"], "x", "2026-01-01T10:00:00+0000");
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    git(&["add", "-A"], "x", "2026-01-01T10:00:00+0000");
    git(&["commit", "-q", "-m", "one"], "Ann", "2026-01-05T09:00:00+0100");
    std::fs::write(dir.join("a.rs"), "fn a() {}\nfn b() {}\n").unwrap();
    std::fs::write(dir.join("b.py"), "print(1)\n").unwrap();
    git(&["add", "-A"], "x", "2026-01-01T10:00:00+0000");
    git(&["commit", "-q", "-m", "two"], "Ben", "2026-01-06T22:30:00-0800");
    let c = load_commits(dir, &LogFilter::default()).unwrap();
    assert_eq!(c.len(), 2);
    assert_eq!(c[0].author, "Ben");
    assert_eq!(c[0].offset_min, -480);
    assert_eq!(c[0].files.len(), 2);
    let only_ann = load_commits(dir, &LogFilter { author: Some("Ann".into()), ..Default::default() }).unwrap();
    assert_eq!(only_ann.len(), 1);
}
