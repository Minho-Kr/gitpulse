[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# gitpulse — 어떤 git 저장소든 누가, 언제, 무엇을 작업하는지와 위험한 곳이 어디인지 보여줘요

gitpulse는 평범한 `git` 명령으로 히스토리를 읽어서 인사이트로 바꿔 줘요. 터미널에서 바로 보는 GitHub 스타일 기여 히트맵, 디렉터리별 소유권과 버스 팩터, 변경이 잦은 핫스팟과 항상 함께 바뀌는 파일들, 그리고 공유하기 좋은 단일 파일 HTML 보고서까지 만들어 줘요. libgit2도, 서버도, 계정도 필요 없어요.

## 핵심 기능

- **터미널 기여 히트맵** — 53주 × 7일 달력을 트루컬러(또는 256색, 파이프로 보낼 때는 일반 블록 문자)로 보여 줘요. 저장소 전체나 한 사람(`--author`)만 볼 수 있고, 연속 기록과 가장 바빴던 날도 알려 줘요. HTML 보고서에도 작성자별 전환이 가능한 같은 달력이 들어가요.
- **소유권과 버스 팩터** — 디렉터리마다 *최근* 변경의 대부분을 누가 맡고 있는지(변경 줄 수와 최근성 반감기로 가중치)를 보여 주고, 변경의 50%를 차지하는 최소 작성자 수인 버스 팩터를 계산해요. 한 사람에게만 의존하는 디렉터리는 경고로 표시해요.
- **핫스팟, 변경 결합도, HTML 보고서** — 가장 많이 바뀌는 파일(변경 수 × 최근 변경 수), 같은 커밋에서 함께 바뀌는 경우가 많은 파일 쌍, 그리고 `gitpulse html -o report.html`로 요약 카드·히트맵·작성자·요일/시간 차트·펀치카드·언어·소유권·핫스팟·결합도를 모두 담은 독립 실행형 페이지 하나를 만들어요.

## 기능

- 요약: 커밋, 작성자, 첫/마지막 커밋, 활동 일수, 파일, 추가/삭제 줄 수
- 작성자별 표: 커밋 수, 비율, 줄 수, 파일 수, 첫/마지막 날짜
- 요일·시간대별 활동(커밋에 기록된 UTC 오프셋으로 계산한 작성자 현지 시간)
- 확장자별 언어 분포(현재 트리의 파일 수와 변경 줄 수)
- 이름 변경을 따라가서 옮겨진 파일의 히스토리도 현재 이름으로 집계해요
- 필터: `--since`, `--until`, `--author`, `--rev`, `--all`, `--merges`, `--` 뒤의 경로
- 모든 명령에서 JSON 출력(`--json`)
- `git`이 PATH에 있으면 Windows, macOS, Linux에서 동작해요

## 설치

```sh
cargo build --release
# binary: target/release/gitpulse  (gitpulse.exe on Windows)
```

PATH에 `git`이 있어야 해요.

## 사용법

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

히트맵(여기서는 색 없이 표시했어요. 터미널에서는 칸이 초록색 사각형으로 보여요):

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

소유권과 버스 팩터:

```text
Repository bus factor: 1  (changes weighted by lines and recency, half-life 180 days)

DIRECTORY                      MAIN OWNER              SHARE  OTHERS                              BUS COMMITS
src                            Alice Kim                 70%  Bob Lee 30%                           1    123 ⚠ bus factor 1
docs                           Chen Wei                 100%                                        1     17 ⚠ single owner
scripts                        Dana Park                100%                                        1      1 ⚠ single owner
```

핫스팟과 결합도:

```text
Hotspots (score = changes × (changes in last 90 days + 1))
 SCORE CHANGES RECENT    CHURN AUTHORS  FILE
  1480      74     19      167       1  ██████████ src/core/engine.rs
   330      33      9       99       1  ██░░░░░░░░ src/ui/main_view.ts
   216      27      7       27       1  █░░░░░░░░░ src/core/engine_test.rs

Change coupling (files that usually change together)
   53%   27×  src/core/engine.rs  ⇄  src/core/engine_test.rs
```

숫자를 계산하는 방법:

- 변경의 최근성 가중치 = 0.5^(경과 기간 / 반감기)이고, 경과 기간은 분석한 커밋 중 가장 최신 커밋을 기준으로 재요(`owners --half-life`, 기본 180일).
- 소유권, 핫스팟, 결합도는 현재 트리에 남아 있는 파일만 계산해요.
- 결합도 = 두 파일을 함께 바꾼 커밋 수 ÷ 두 파일 커밋 수의 평균이에요. 30개가 넘는 파일을 건드린 커밋은 제외해요.
- 히트맵은 오늘 날짜에서 끝나고, 히스토리가 1년보다 오래됐다면 마지막 커밋 날짜에서 끝나요(`heatmap --end YYYY-MM-DD`로 지정할 수 있어요).

## 라이선스

[Apache License 2.0](LICENSE-APACHE)과 [MIT 라이선스](LICENSE-MIT) 중 원하는 쪽을 골라 쓸 수 있어요.
