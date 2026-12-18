[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# gitpulse — who works on what, when, and where the risk is in any git repository

gitpulse reads your history with the plain `git` command and turns it into insights: a GitHub-style contribution heatmap right in the terminal, ownership and bus factor per directory, churn hotspots and files that always change together, plus a polished single-file HTML report you can share. No libgit2, no server, no account.

## Killer features

- **Contribution heatmap in the terminal** — a 53-week × 7-day calendar in truecolor (or 256 colors, or plain block characters when piped), for the whole repo or one author (`--author`), with streaks and the busiest day. The HTML report has the same calendar with a per-author switcher.
- **Ownership and bus factor** — for every directory, who owns most of the *recent* changes (weighted by lines changed and a recency half-life), and the bus factor: the fewest authors that cover 50% of the changes. Directories that depend on one person are flagged.
- **Hotspots, change coupling and HTML report** — files with the most churn (changes × recent changes), file pairs that usually change in the same commit, and `gitpulse html -o report.html`: one self-contained page with summary cards, heatmap, authors, weekday/hour charts, punch card, languages, ownership, hotspots and coupling.

## Features

- Summary: commits, authors, first/last commit, active days, files, lines added/removed
- Per-author table with commits, share, lines, files and first/last dates
- Activity by weekday and hour (author local time, from the commit's own UTC offset)
- Language breakdown by extension (files in the current tree and lines changed)
- Follows renames, so history of a moved file counts for its current name
- Filters: `--since`, `--until`, `--author`, `--rev`, `--all`, `--merges`, paths after `--`
- JSON output for every command (`--json`)
- Works on Windows, macOS and Linux wherever `git` is on PATH

## Install

```sh
cargo build --release
# binary: target/release/gitpulse  (gitpulse.exe on Windows)
```

Requires `git` on PATH.

## Usage

```sh
gitpulse                          # overview of the repo in the current folder
gitpulse -C ~/src/project --since "6 months ago"
gitpulse authors
gitpulse activity
gitpulse heatmap --author "Alice"
gitpulse owners -d 2 --risky
gitpulse hotspots -n 20
gitpulse html -o report.html
gitpulse summary --json > stats.json
gitpulse authors -- src/          # only history under src/
```

```text
gp-demo — git pulse
filter: since 2026-06-01
  Commits: 86 on 69 active days
  Authors: 4
  History: 2026-06-03 → 2026-12-17 (6 months)
    Files: 7 in tree, 7 touched in history
    Lines: +231 / -0 (net +231)
Languages: Rust 43%, TypeScript 14%, Markdown 14%, Shell 14%, Image 14%

AUTHOR                   COMMITS      %                       ADDED   REMOVED  FILES  FIRST      LAST
Alice Kim                     53  61.6%  ██████████░░░░░░      +140        -0      3  2026-06-12 2026-12-17
Bob Lee                       21  24.4%  ████░░░░░░░░░░░░       +60        -0      1  2026-06-03 2026-12-15
Chen Wei                      11  12.8%  ██░░░░░░░░░░░░░░       +30        -0      2  2026-06-09 2026-12-16
Dana Park                      1   1.2%  ░░░░░░░░░░░░░░░░        +1        -0      1  2026-12-12 2026-12-12
```

Heatmap (shown here without colors; in a terminal the cells are green squares):

```text
140 commits from 2025-12-14 to 2026-12-17
        Jan       Feb     Mar     Apr     May       Jun     Jul     Aug       Sep     Oct       Nov     Dec
    · · · · · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ ·
Mon · · · · · · · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · ·
    · · · · · · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░
Wed · · · · · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ ░
    · · · · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · ░
Fri · · · · · · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · ·
    · · · · · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · ░ · · █ · · ░ · · ░ · · █
    Less · ░ ▒ ▓ █ More
    longest streak 3 days · current streak 3 days · busiest day 2026-01-31 (2 commits)
```

Ownership and bus factor:

```text
Repository bus factor: 1  (changes weighted by lines and recency, half-life 180 days)

DIRECTORY                      MAIN OWNER              SHARE  OTHERS                              BUS COMMITS
src                            Alice Kim                 70%  Bob Lee 30%                           1    123 ⚠ bus factor 1
docs                           Chen Wei                 100%                                        1     17 ⚠ single owner
scripts                        Dana Park                100%                                        1      1 ⚠ single owner
```

Hotspots and coupling:

```text
Hotspots (score = changes × (changes in last 90 days + 1))
 SCORE CHANGES RECENT    CHURN AUTHORS  FILE
  1480      74     19      167       1  ██████████ src/core/engine.rs
   330      33      9       99       1  ██░░░░░░░░ src/ui/main_view.ts
   216      27      7       27       1  █░░░░░░░░░ src/core/engine_test.rs

Change coupling (files that usually change together)
   53%   27×  src/core/engine.rs  ⇄  src/core/engine_test.rs
```

How the numbers are computed:

- Recency weight of a change = 0.5^(age / half-life), with age measured from the newest commit analyzed (`owners --half-life`, default 180 days).
- Ownership, hotspots and coupling only count files that still exist in the current tree.
- Coupling degree = commits that changed both files ÷ average number of commits of the two files; commits touching more than 30 files are ignored.
- The heatmap ends today, or on the last commit if the history is older than a year (`heatmap --end YYYY-MM-DD` to choose).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option. Unless you explicitly state otherwise, any contribution you submit for inclusion in this project, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
