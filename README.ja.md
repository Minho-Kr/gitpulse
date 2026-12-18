[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# gitpulse — どんな git リポジトリでも、誰がいつ何に取り組み、どこにリスクがあるかが分かる

gitpulse は素の `git` コマンドで履歴を読み取り、インサイトに変えます。ターミナル上の GitHub 風コントリビューションヒートマップ、ディレクトリごとのオーナーシップとバスファクター、変更の多いホットスポットと常に一緒に変わるファイル、そして共有しやすい単一ファイルの HTML レポートを作成します。libgit2 もサーバーもアカウントも不要です。

## キラー機能

- **ターミナルのコントリビューションヒートマップ** — 53 週 × 7 日のカレンダーをトゥルーカラー（または 256 色、パイプ時はプレーンなブロック文字）で表示します。リポジトリ全体でも 1 人（`--author`）でも表示でき、連続記録と最も忙しかった日も分かります。HTML レポートにも作者ごとに切り替えられる同じカレンダーがあります。
- **オーナーシップとバスファクター** — 各ディレクトリについて、*最近の*変更の大部分を誰が担っているか（変更行数と新しさの半減期で重み付け）と、変更の 50% をカバーする最少人数であるバスファクターを示します。1 人に依存するディレクトリには警告が付きます。
- **ホットスポット、変更の結合度、HTML レポート** — 最もよく変更されるファイル（変更数 × 最近の変更数）、同じコミットで一緒に変わることが多いファイルのペア、そして `gitpulse html -o report.html` によるサマリーカード・ヒートマップ・作者・曜日/時間帯チャート・パンチカード・言語・オーナーシップ・ホットスポット・結合度をすべて含む 1 ページの自己完結型レポート。

## 機能

- サマリー: コミット数、作者数、最初/最後のコミット、活動日数、ファイル数、追加/削除行数
- 作者別の表: コミット数、割合、行数、ファイル数、最初/最後の日付
- 曜日・時間帯別のアクティビティ（コミットに記録された UTC オフセットによる作者の現地時間）
- 拡張子ごとの言語内訳（現在のツリーのファイル数と変更行数）
- リネームを追跡し、移動したファイルの履歴も現在の名前で集計
- フィルター: `--since`、`--until`、`--author`、`--rev`、`--all`、`--merges`、`--` の後のパス
- すべてのコマンドで JSON 出力（`--json`）
- `git` が PATH にあれば Windows・macOS・Linux で動作

## インストール

```sh
cargo build --release
# binary: target/release/gitpulse  (gitpulse.exe on Windows)
```

PATH に `git` が必要です。

## 使い方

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

ヒートマップ（ここでは色なしで表示しています。ターミナルではセルが緑の四角になります）:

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

オーナーシップとバスファクター:

```text
Repository bus factor: 1  (changes weighted by lines and recency, half-life 180 days)

DIRECTORY                      MAIN OWNER              SHARE  OTHERS                              BUS COMMITS
src                            Alice Kim                 70%  Bob Lee 30%                           1    123 ⚠ bus factor 1
docs                           Chen Wei                 100%                                        1     17 ⚠ single owner
scripts                        Dana Park                100%                                        1      1 ⚠ single owner
```

ホットスポットと結合度:

```text
Hotspots (score = changes × (changes in last 90 days + 1))
 SCORE CHANGES RECENT    CHURN AUTHORS  FILE
  1480      74     19      167       1  ██████████ src/core/engine.rs
   330      33      9       99       1  ██░░░░░░░░ src/ui/main_view.ts
   216      27      7       27       1  █░░░░░░░░░ src/core/engine_test.rs

Change coupling (files that usually change together)
   53%   27×  src/core/engine.rs  ⇄  src/core/engine_test.rs
```

数値の計算方法:

- 変更の新しさの重み = 0.5^(経過時間 / 半減期)。経過時間は分析対象の最新コミットから測ります（`owners --half-life`、既定 180 日）。
- オーナーシップ・ホットスポット・結合度は、現在のツリーに存在するファイルだけを数えます。
- 結合度 = 両方のファイルを変更したコミット数 ÷ 2 つのファイルのコミット数の平均。30 を超えるファイルに触れるコミットは除外します。
- ヒートマップは今日で終わります。履歴が 1 年より古い場合は最後のコミットで終わります（`heatmap --end YYYY-MM-DD` で指定可能）。

## ライセンス

[Apache License 2.0](LICENSE-APACHE) または [MIT License](LICENSE-MIT) のいずれかを選んで利用できます。
