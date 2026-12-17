//! Single-file HTML report (inline CSS/SVG, a few lines of JS, no external resources).

use crate::heatmap::{Heatmap, RGB};
use crate::report::Report;
use crate::stats::{fmt_date, fmt_span};
use chrono::Datelike;
use std::fmt::Write;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The contribution calendar as an SVG.
pub fn heatmap_svg(h: &Heatmap) -> String {
    let cs = 11;
    let gap = 3;
    let left = 30;
    let top = 18;
    let w = left + h.weeks.len() * (cs + gap) + 4;
    let hgt = top + 7 * (cs + gap) + 4;
    let mut s = format!("<svg class=\"heat\" viewBox=\"0 0 {w} {hgt}\" xmlns=\"http://www.w3.org/2000/svg\">");
    let mut last_label = -10i64;
    for wk in 0..h.weeks.len() {
        if let Some(d) = (0..7).map(|d| h.date(wk, d)).find(|d| d.day() == 1) {
            if wk as i64 - last_label >= 3 {
                let _ = write!(s, "<text x=\"{}\" y=\"11\" class=\"lbl\">{}</text>", left + wk * (cs + gap), d.format("%b"));
                last_label = wk as i64;
            }
        }
    }
    for (d, name) in [(1, "Mon"), (3, "Wed"), (5, "Fri")] {
        let _ = write!(s, "<text x=\"0\" y=\"{}\" class=\"lbl\">{name}</text>", top + d * (cs + gap) + 9);
    }
    for wk in 0..h.weeks.len() {
        for d in 0..7 {
            if !h.in_range(wk, d) {
                continue;
            }
            let n = h.weeks[wk][d];
            let (r, g, b) = RGB[h.level(n) as usize];
            let fill = if n == 0 { "var(--empty)".to_string() } else { format!("rgb({r},{g},{b})") };
            let _ = write!(
                s,
                "<rect x=\"{}\" y=\"{}\" width=\"{cs}\" height=\"{cs}\" rx=\"2\" fill=\"{fill}\"><title>{} commit{} on {}</title></rect>",
                left + wk * (cs + gap),
                top + d * (cs + gap),
                n,
                if n == 1 { "" } else { "s" },
                h.date(wk, d).format("%a %Y-%m-%d")
            );
        }
    }
    s.push_str("</svg>");
    s
}

fn bars_svg(values: &[u32], labels: &[String], height: usize) -> String {
    let max = values.iter().cloned().max().unwrap_or(0).max(1) as f64;
    let bw = 22;
    let w = values.len() * bw + 4;
    let h = height + 34;
    let mut s = format!("<svg class=\"bars\" viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">");
    for (i, v) in values.iter().enumerate() {
        let bh = (*v as f64 / max * height as f64).round() as usize;
        let x = 2 + i * bw;
        let _ = write!(
            s,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{bh}\" rx=\"2\" class=\"bar\"><title>{}: {v}</title></rect>",
            x + 2,
            height + 14 - bh,
            bw - 4,
            esc(&labels[i])
        );
        if *v > 0 {
            let _ = write!(s, "<text x=\"{}\" y=\"{}\" class=\"val\">{v}</text>", x + bw / 2, height + 12 - bh);
        }
        let _ = write!(s, "<text x=\"{}\" y=\"{}\" class=\"lbl c\">{}</text>", x + bw / 2, height + 28, esc(&labels[i]));
    }
    s.push_str("</svg>");
    s
}

fn punchcard_svg(grid: &[[u32; 24]; 7]) -> String {
    let max = grid.iter().flatten().cloned().max().unwrap_or(0).max(1) as f64;
    let cw = 26;
    let left = 36;
    let w = left + 24 * cw;
    let h = 7 * cw + 20;
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let mut s = format!("<svg class=\"punch\" viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">");
    for (d, name) in days.iter().enumerate() {
        let _ = write!(s, "<text x=\"0\" y=\"{}\" class=\"lbl\">{name}</text>", d * cw + cw / 2 + 4);
        for (hr, &v) in grid[d].iter().enumerate() {
            if v > 0 {
                let r = 2.0 + (v as f64 / max).sqrt() * (cw as f64 / 2.0 - 3.0);
                let _ = write!(
                    s,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{r:.1}\" class=\"dot\"><title>{name} {hr:02}:00 — {v} commits</title></circle>",
                    left + hr * cw + cw / 2,
                    d * cw + cw / 2
                );
            }
        }
    }
    for hr in (0..24).step_by(3) {
        let _ = write!(s, "<text x=\"{}\" y=\"{}\" class=\"lbl c\">{hr:02}</text>", left + hr * cw + cw / 2, 7 * cw + 14);
    }
    s.push_str("</svg>");
    s
}

const PALETTE: [&str; 10] = ["#3b82f6", "#f97316", "#10b981", "#a855f7", "#ef4444", "#eab308", "#06b6d4", "#ec4899", "#84cc16", "#64748b"];

pub fn render(r: &Report) -> String {
    let s = &r.summary;
    let mut b = String::new();
    let _ = write!(b, "<header><h1>{}</h1><div class=\"sub\">gitpulse report · generated {}{}</div></header>", esc(&r.repo), esc(&r.generated), if r.filter.is_empty() { String::new() } else { format!(" · {}", esc(&r.filter)) });
    // cards
    let span = match (s.first_commit, s.last_commit) {
        (Some(a), Some(z)) => format!("{} → {} ({})", fmt_date(a), fmt_date(z), fmt_span(a, z)),
        _ => "-".into(),
    };
    b.push_str("<section class=\"cards\">");
    for (k, v) in [
        ("Commits", num(s.commits as u64)),
        ("Authors", num(s.authors as u64)),
        ("Active days", num(s.active_days as u64)),
        ("Files now", s.files_now.map(|n| num(n as u64)).unwrap_or_else(|| "-".into())),
        ("Lines added", format!("+{}", num(s.added))),
        ("Lines removed", format!("−{}", num(s.removed))),
        ("Bus factor", r.repo_bus_factor.to_string()),
    ] {
        let _ = write!(b, "<div class=\"card\"><div class=\"k\">{k}</div><div class=\"v\">{v}</div></div>");
    }
    b.push_str("</section>");
    let _ = write!(b, "<p class=\"sub\">History: {}</p>", esc(&span));

    // heatmap
    let h = &r.heatmap;
    let _ = write!(
        b,
        "<section><h2>Contributions</h2><div class=\"row\"><select id=\"who\"><option value=\"all\">Everyone</option>"
    );
    for (i, a) in r.author_heatmaps.iter().enumerate() {
        let _ = write!(b, "<option value=\"a{i}\">{}</option>", esc(&a.author));
    }
    b.push_str("</select></div>");
    let stat = |h: &Heatmap| {
        format!(
            "<p class=\"sub\">{} commits from {} to {} · longest streak {} days · current streak {} days{}</p>",
            h.total,
            h.start,
            h.end,
            h.longest_streak,
            h.current_streak,
            h.busiest_day.map(|(d, n)| format!(" · busiest day {d} ({n})")).unwrap_or_default()
        )
    };
    let _ = write!(b, "<div class=\"hm\" id=\"hm-all\">{}{}</div>", heatmap_svg(h), stat(h));
    for (i, a) in r.author_heatmaps.iter().enumerate() {
        let _ = write!(b, "<div class=\"hm\" id=\"hm-a{i}\" hidden>{}{}</div>", heatmap_svg(&a.heatmap), stat(&a.heatmap));
    }
    b.push_str("<div class=\"legend\">Less ");
    for (i, (rr, g, bb)) in RGB.iter().enumerate() {
        let fill = if i == 0 { "var(--empty)".to_string() } else { format!("rgb({rr},{g},{bb})") };
        let _ = write!(b, "<i style=\"background:{fill}\"></i>");
    }
    b.push_str(" More</div></section>");

    // authors
    b.push_str("<section><h2>Authors</h2><table><tr><th>Author</th><th class=\"n\">Commits</th><th class=\"n\">%</th><th class=\"n\">Added</th><th class=\"n\">Removed</th><th class=\"n\">Files</th><th>First</th><th>Last</th></tr>");
    for a in r.authors.iter().take(r.authors.len().min(50)) {
        let pct = 100.0 * a.commits as f64 / s.commits.max(1) as f64;
        let _ = write!(
            b,
            "<tr><td>{}</td><td class=\"n\">{}</td><td class=\"n\"><span class=\"pbar\" style=\"width:{:.0}px\"></span>{pct:.1}</td><td class=\"n add\">+{}</td><td class=\"n del\">−{}</td><td class=\"n\">{}</td><td>{}</td><td>{}</td></tr>",
            esc(&a.name), a.commits, pct * 0.6, num(a.added), num(a.removed), a.files, fmt_date(a.first), fmt_date(a.last)
        );
    }
    b.push_str("</table></section>");

    // activity
    let wd: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].iter().map(|s| s.to_string()).collect();
    let hrs: Vec<String> = (0..24).map(|h| format!("{h:02}")).collect();
    let _ = write!(
        b,
        "<section><h2>Activity</h2><div class=\"grid2\"><div><h3>By weekday</h3>{}</div><div><h3>By hour (author local time)</h3>{}</div></div><h3>Punch card</h3>{}</section>",
        bars_svg(&r.activity.weekday, &wd, 90),
        bars_svg(&r.activity.hour, &hrs, 90),
        punchcard_svg(&r.activity.grid)
    );

    // languages
    let total_files: usize = r.languages.iter().map(|l| l.files).sum();
    if total_files > 0 {
        b.push_str("<section><h2>Languages</h2><div class=\"stack\">");
        for (i, l) in r.languages.iter().filter(|l| l.files > 0).take(10).enumerate() {
            let pct = 100.0 * l.files as f64 / total_files as f64;
            let _ = write!(b, "<span style=\"width:{pct:.2}%;background:{}\" title=\"{} {pct:.1}%\"></span>", PALETTE[i % 10], esc(&l.language));
        }
        b.push_str("</div><table><tr><th>Language</th><th class=\"n\">Files</th><th class=\"n\">%</th><th class=\"n\">Lines changed</th></tr>");
        for (i, l) in r.languages.iter().take(15).enumerate() {
            let _ = write!(
                b,
                "<tr><td><i class=\"sw\" style=\"background:{}\"></i>{}</td><td class=\"n\">{}</td><td class=\"n\">{:.1}</td><td class=\"n\">{}</td></tr>",
                if l.files > 0 && i < 10 { PALETTE[i % 10] } else { "transparent" },
                esc(&l.language),
                l.files,
                100.0 * l.files as f64 / total_files as f64,
                num(l.churn)
            );
        }
        b.push_str("</table></section>");
    }

    // ownership
    b.push_str("<section><h2>Ownership &amp; bus factor</h2><p class=\"sub\">Share of recent changes per directory, weighted by lines changed and recency. Bus factor = fewest authors covering 50% of the changes. Highlighted rows depend on a single person.</p><table><tr><th>Directory</th><th>Main owner</th><th class=\"n\">Share</th><th>Others</th><th class=\"n\">Authors</th><th class=\"n\">Commits</th><th class=\"n\">Bus factor</th></tr>");
    for o in r.ownership.iter().take(40) {
        let main = o.owners.first();
        let others: Vec<String> = o.owners.iter().skip(1).take(3).map(|x| format!("{} {:.0}%", esc(&x.author), x.share * 100.0)).collect();
        let _ = write!(
            b,
            "<tr class=\"{}\"><td><code>{}</code></td><td>{}</td><td class=\"n\">{:.0}%</td><td class=\"mut\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}{}</td></tr>",
            if o.risky() { "risk" } else { "" },
            esc(&o.dir),
            main.map(|m| esc(&m.author)).unwrap_or_default(),
            main.map(|m| m.share * 100.0).unwrap_or(0.0),
            others.join(", "),
            o.authors,
            o.commits,
            o.bus_factor,
            if o.single_owner { " ⚠ single owner" } else if o.risky() { " ⚠" } else { "" }
        );
    }
    b.push_str("</table></section>");

    // hotspots
    b.push_str("<section><h2>Hotspots</h2><p class=\"sub\">Files that change often and recently. Score = changes × (recent changes + 1).</p><table><tr><th>File</th><th class=\"n\">Score</th><th class=\"n\">Changes</th><th class=\"n\">Recent</th><th class=\"n\">Lines churned</th><th class=\"n\">Authors</th></tr>");
    let maxs = r.hotspots.first().map(|h| h.score).unwrap_or(1).max(1) as f64;
    for h in &r.hotspots {
        let _ = write!(
            b,
            "<tr><td><code>{}</code></td><td class=\"n\"><span class=\"pbar hot\" style=\"width:{:.0}px\"></span>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td></tr>",
            esc(&h.path), 60.0 * h.score as f64 / maxs, h.score, h.changes, h.recent, num(h.churn), h.authors
        );
    }
    b.push_str("</table></section>");

    b.push_str("<section><h2>Change coupling</h2><p class=\"sub\">Files that usually change in the same commit (degree = shared commits ÷ average commits of the two files).</p>");
    if r.coupling.is_empty() {
        b.push_str("<p class=\"mut\">No file pairs changed together often enough.</p>");
    } else {
        b.push_str("<table><tr><th>File A</th><th>File B</th><th class=\"n\">Together</th><th class=\"n\">Degree</th></tr>");
        for c in &r.coupling {
            let _ = write!(b, "<tr><td><code>{}</code></td><td><code>{}</code></td><td class=\"n\">{}</td><td class=\"n\">{:.0}%</td></tr>", esc(&c.a), esc(&c.b), c.together, c.degree * 100.0);
        }
        b.push_str("</table>");
    }
    b.push_str("</section>");

    TEMPLATE.replace("{{TITLE}}", &esc(&format!("gitpulse — {}", r.repo))).replace("{{BODY}}", &b)
}

const TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{{TITLE}}</title>
<style>
:root{--bg:#f6f8fa;--fg:#1f2328;--mut:#656d76;--card:#fff;--line:#d0d7de;--empty:#ebedf0;--acc:#2f81f7}
@media(prefers-color-scheme:dark){:root{--bg:#0d1117;--fg:#e6edf3;--mut:#8d96a0;--card:#161b22;--line:#30363d;--empty:#2d333b}}
*{box-sizing:border-box}body{margin:0 auto;max-width:1100px;padding:20px;font:14px/1.45 system-ui,-apple-system,Segoe UI,sans-serif;background:var(--bg);color:var(--fg)}
h1{margin:0;font-size:24px}h2{font-size:17px;margin:0 0 10px}h3{font-size:13px;margin:8px 0;color:var(--mut);font-weight:600}
section{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:16px;margin:14px 0}
.sub,.mut{color:var(--mut);font-size:12.5px}.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:10px;background:none;border:0;padding:0}
.card{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:10px 12px}.card .k{color:var(--mut);font-size:12px}.card .v{font-size:20px;font-weight:600}
table{border-collapse:collapse;width:100%;font-size:13px}th,td{padding:5px 8px;border-bottom:1px solid var(--line);text-align:left;vertical-align:middle}th{color:var(--mut);font-weight:600}
td.n,th.n{text-align:right;white-space:nowrap}.add{color:#1a7f37}.del{color:#cf222e}code{font-size:12.5px}
tr.risk td{background:rgba(207,34,46,.09)}tr.risk td:last-child{color:#cf222e;font-weight:600}
.pbar{display:inline-block;height:8px;background:var(--acc);border-radius:2px;margin-right:6px;vertical-align:middle;opacity:.7}.pbar.hot{background:#f97316}
svg{width:100%;height:auto;display:block}svg .lbl{font-size:10px;fill:var(--mut)}svg .c{text-anchor:middle}svg .val{font-size:9px;fill:var(--mut);text-anchor:middle}
svg .bar{fill:var(--acc)}svg .dot{fill:var(--acc);opacity:.8}svg.heat rect:hover{stroke:var(--fg)}
.grid2{display:grid;grid-template-columns:1fr 2fr;gap:16px}@media(max-width:800px){.grid2{grid-template-columns:1fr}}
.legend{font-size:12px;color:var(--mut);display:flex;align-items:center;gap:3px;justify-content:flex-end}.legend i{width:11px;height:11px;border-radius:2px;display:inline-block}
.row{margin-bottom:8px}select{font:inherit;padding:3px 6px;border-radius:6px;border:1px solid var(--line);background:var(--card);color:var(--fg)}
.stack{display:flex;height:10px;border-radius:5px;overflow:hidden;margin-bottom:10px}.stack span{display:block;height:100%}
.sw{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:6px}
</style></head><body>
{{BODY}}
<p class="sub">Generated by gitpulse from <code>git log --numstat</code>. Self-contained file: no network access needed.</p>
<script>
document.getElementById('who').addEventListener('change',function(e){
  document.querySelectorAll('.hm').forEach(function(d){d.hidden=d.id!=='hm-'+e.target.value;});
});
</script>
</body></html>
"##;
