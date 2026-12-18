[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# gitpulse — 看清任意 git 仓库中谁在何时做了什么，以及风险在哪里

gitpulse 通过普通的 `git` 命令读取历史并转化为洞察：直接在终端中显示的 GitHub 风格贡献热力图、按目录的代码归属与巴士因子、改动频繁的热点文件和总是一起修改的文件，以及便于分享的单文件 HTML 报告。无需 libgit2、无需服务器、无需账号。

## 杀手级功能

- **终端贡献热力图** — 以真彩色（或 256 色，管道输出时使用普通方块字符）显示 53 周 × 7 天的日历，可查看整个仓库或单个作者（`--author`），并显示连续提交天数和最忙的一天。HTML 报告中也有同样的日历，并可按作者切换。
- **代码归属与巴士因子** — 对每个目录，显示谁负责了大部分*近期*改动（按改动行数和时间衰减半衰期加权），以及巴士因子：覆盖 50% 改动所需的最少作者数。只依赖一个人的目录会被标记。
- **热点、改动耦合与 HTML 报告** — 改动最多的文件（改动次数 × 近期改动次数）、经常在同一次提交中一起修改的文件对，以及 `gitpulse html -o report.html`：一个包含概要卡片、热力图、作者、星期/小时图表、打卡图、语言、归属、热点和耦合的自包含页面。

## 功能

- 概要：提交数、作者数、首次/最后一次提交、活跃天数、文件数、新增/删除行数
- 按作者统计：提交数、占比、行数、文件数、首次/最后日期
- 按星期和小时统计活动（根据提交自带的 UTC 偏移换算为作者当地时间）
- 按扩展名统计语言（当前树中的文件数和改动行数）
- 跟踪重命名，被移动文件的历史也会计入其当前名称
- 过滤：`--since`、`--until`、`--author`、`--rev`、`--all`、`--merges`、`--` 之后的路径
- 所有命令均支持 JSON 输出（`--json`）
- 只要 PATH 中有 `git`，即可在 Windows、macOS、Linux 上运行

## 安装

```sh
cargo build --release
# binary: target/release/gitpulse  (gitpulse.exe on Windows)
```

需要 PATH 中有 `git`。

## 用法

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

热力图（此处不带颜色显示；在终端中单元格为绿色方块）：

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

代码归属与巴士因子：

```text
Repository bus factor: 1  (changes weighted by lines and recency, half-life 180 days)

DIRECTORY                      MAIN OWNER              SHARE  OTHERS                              BUS COMMITS
src                            Alice Kim                 70%  Bob Lee 30%                           1    123 ⚠ bus factor 1
docs                           Chen Wei                 100%                                        1     17 ⚠ single owner
scripts                        Dana Park                100%                                        1      1 ⚠ single owner
```

热点与耦合：

```text
Hotspots (score = changes × (changes in last 90 days + 1))
 SCORE CHANGES RECENT    CHURN AUTHORS  FILE
  1480      74     19      167       1  ██████████ src/core/engine.rs
   330      33      9       99       1  ██░░░░░░░░ src/ui/main_view.ts
   216      27      7       27       1  █░░░░░░░░░ src/core/engine_test.rs

Change coupling (files that usually change together)
   53%   27×  src/core/engine.rs  ⇄  src/core/engine_test.rs
```

数值的计算方式：

- 改动的时间权重 = 0.5^(时长 / 半衰期)，时长从所分析的最新提交起算（`owners --half-life`，默认 180 天）。
- 归属、热点和耦合只统计当前树中仍存在的文件。
- 耦合度 = 同时修改两个文件的提交数 ÷ 两个文件各自提交数的平均值；修改超过 30 个文件的提交会被忽略。
- 热力图截止到今天；若历史早于一年前，则截止到最后一次提交（可用 `heatmap --end YYYY-MM-DD` 指定）。

## 许可证

可任选 [Apache License 2.0](LICENSE-APACHE) 或 [MIT License](LICENSE-MIT) 使用。
