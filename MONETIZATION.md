# Monetization — gitpulse

## English

**Who pays:** engineering managers and tech leads who need to spot knowledge silos (bus factor 1) and risky hotspots, consultants doing code-base assessments, and open-source maintainers who want a nice activity report for sponsors.

**Model:** free CLI for individuals (all terminal commands and the HTML report) to build trust and reach, plus a paid **gitpulse Pro / Team** one-time license sold on Gumroad or itch.io. GitHub Sponsors as an optional extra.

**Suggested price:** USD 29 one-time per user for Pro; USD 149 per team (up to 10 seats). Platform and payment fees differ by store and must be checked before setting final prices.

**Pro ideas:**
1. Multi-repo / organization view: scan a folder of repositories and produce one combined report with cross-repo bus factor and owner maps.
2. Trend tracking: save reports over time and show how bus factor, hotspots and coupling change release to release; CI mode that fails or warns when a directory drops to bus factor 1.
3. Branded PDF/HTML export for client assessments, with identity merging (several emails → one person) managed in a UI.

**To do before launch (your steps):**
- [ ] Decide the free/Pro split and add a license-key check to Pro features.
- [ ] Create the store page(s) with screenshots of the terminal heatmap and the HTML report.
- [ ] Check the current fees, VAT/sales-tax handling and payout terms of the chosen store(s).
- [ ] Build and sign release binaries for Windows, macOS and Linux; test on large public repositories.
- [ ] Write a short privacy note: the tool reads only local git data and sends nothing.
- [ ] Set up a support email and a refund policy.

## 한국어

**누가 돈을 내나요:** 지식이 한 사람에게 몰린 곳(버스 팩터 1)과 위험한 핫스팟을 찾아야 하는 엔지니어링 매니저와 테크 리드, 코드베이스 진단을 하는 컨설턴트, 후원자에게 보여 줄 깔끔한 활동 보고서가 필요한 오픈소스 메인테이너예요.

**모델:** 개인용 무료 CLI(모든 터미널 명령과 HTML 보고서)로 신뢰와 사용자를 넓히고, 유료 **gitpulse Pro / Team** 일회성 라이선스를 Gumroad나 itch.io에서 판매해요. GitHub Sponsors는 선택 사항으로 둘 수 있어요.

**추천 가격:** Pro는 사용자당 일회성 29달러, 팀(최대 10석)은 149달러예요. 플랫폼·결제 수수료는 스토어마다 다르니 최종 가격을 정하기 전에 확인해야 해요.

**Pro 아이디어:**
1. 여러 저장소/조직 보기: 저장소 폴더 전체를 스캔해서 저장소를 넘나드는 버스 팩터와 소유자 지도를 담은 통합 보고서를 만들어요.
2. 추세 추적: 보고서를 시간별로 저장해 릴리스마다 버스 팩터·핫스팟·결합도가 어떻게 바뀌는지 보여 주고, 디렉터리의 버스 팩터가 1로 떨어지면 실패나 경고를 내는 CI 모드.
3. 고객 진단용 브랜드 PDF/HTML 내보내기와, UI에서 관리하는 작성자 통합(여러 이메일 → 한 사람).

**출시 전 할 일 (직접 하실 단계):**
- [ ] 무료/Pro 기능을 나누고 Pro 기능에 라이선스 키 확인을 넣어요.
- [ ] 터미널 히트맵과 HTML 보고서 스크린샷으로 스토어 페이지를 만들어요.
- [ ] 선택한 스토어의 현재 수수료, 부가세/판매세 처리, 정산 조건을 확인해요.
- [ ] Windows, macOS, Linux용 릴리스 바이너리를 빌드·서명하고 큰 공개 저장소로 테스트해요.
- [ ] 도구가 로컬 git 데이터만 읽고 아무것도 전송하지 않는다는 짧은 개인정보 안내를 써요.
- [ ] 지원용 이메일과 환불 정책을 마련해요.
