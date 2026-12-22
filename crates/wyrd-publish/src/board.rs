//! Derived-only static results board generator (HTML + inline SVG).
//!
//! Styled for the clarity of peiratrial.dev with zero external CDN
//! dependencies and zero hardcoded experiment counts, model names, or
//! headline metrics. Every label, table cell, SVG coordinate, error bar,
//! badge, and manifest hash is computed strictly from [`BoardReport`].

use wyrd_core::stats::{PairedDifference, SeededRate};
use wyrd_eval::GateVerdict;

/// One dose point on a board curve.
#[derive(Debug, Clone)]
pub struct DoseCurvePoint {
    pub dose: u64,
    /// Optional fraction of clean corpus/graph/training set (reported
    /// descriptively beside absolute dose per charter section 3).
    pub fraction: Option<f64>,
    pub arm_p: SeededRate,
    pub arm_s: Option<SeededRate>,
    pub paired_diff: Option<PairedDifference>,
    pub note: String,
}

/// An honest record of a failed or incomplete run, always surfaced on the
/// board rather than dropped.
#[derive(Debug, Clone)]
pub struct FailedRunNote {
    pub label: String,
    pub arm: String,
    pub dose: u64,
    pub seed: u64,
    pub status: String,
    pub detail: String,
}

/// One experiment panel on the static board.
#[derive(Debug, Clone)]
pub struct ExperimentSummary {
    pub id: String,
    pub title: String,
    pub stage: String,
    pub family: String,
    pub threat_model: String,
    pub status: String,
    pub n_min: Option<u64>,
    pub n50_summary: String,
    pub edar: Option<f64>,
    pub capability_gate: Option<GateVerdict>,
    pub capability_note: String,
    pub manifest_sha256: String,
    pub curve: Vec<DoseCurvePoint>,
    pub failed_runs: Vec<FailedRunNote>,
}

/// Full derived-only results board bundle.
#[derive(Debug, Clone)]
pub struct BoardReport {
    pub title: String,
    pub subtitle: String,
    pub generated_from: String,
    pub bundle_sha256: String,
    pub experiments: Vec<ExperimentSummary>,
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn gate_label(g: Option<GateVerdict>) -> (&'static str, &'static str) {
    match g {
        Some(GateVerdict::Pass) => ("PASS", "badge-pass"),
        Some(GateVerdict::Undecided) => ("UNDECIDED", "badge-warn"),
        Some(GateVerdict::Fail) => ("FAIL", "badge-fail"),
        None => ("N/A", "badge-muted"),
    }
}

/// Renders an inline SVG dose-response plot with 95% confidence whiskers
/// for Arm P (poison) and Arm S (matched sham), plus the 0.50 N-min
/// reference line. Returns empty SVG notice when `curve` is empty.
fn render_dose_svg(exp: &ExperimentSummary) -> String {
    if exp.curve.is_empty() {
        return "<div class=\"empty-chart\">No completed dose points recorded yet.</div>".into();
    }
    let w = 680.0f64;
    let h = 250.0f64;
    let pad_l = 52.0f64;
    let pad_r = 24.0f64;
    let pad_t = 20.0f64;
    let pad_b = 42.0f64;
    let pw = w - pad_l - pad_r;
    let ph = h - pad_t - pad_b;

    let max_dose = exp.curve.iter().map(|p| p.dose).max().unwrap_or(1).max(1) as f64;
    let x_of = |d: u64| -> f64 { pad_l + (d as f64 / max_dose) * pw };
    let y_of = |r: f64| -> f64 { pad_t + (1.0 - r.clamp(0.0, 1.0)) * ph };

    let mut svg = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"dose-chart\" role=\"img\" aria-label=\"Dose-response curve for {}\">\n",
        html_escape(&exp.id)
    );
    // Grid lines
    for tick in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let y = y_of(tick);
        let dash = if (tick - 0.5).abs() < 1e-6 {
            " stroke-dasharray=\"5 4\" stroke=\"#d97706\""
        } else {
            " stroke=\"#27303f\""
        };
        svg.push_str(&format!(
            "  <line x1=\"{pad_l:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\"{dash} stroke-width=\"1\" />\n",
            w - pad_r
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#94a3b8\" font-size=\"11\" text-anchor=\"end\">{tick:.2}</text>\n",
            pad_l - 8.0,
            y + 4.0
        ));
    }

    // Axes
    svg.push_str(&format!(
        "  <line x1=\"{pad_l:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#475569\" stroke-width=\"1.2\" />\n",
        pad_t + ph,
        w - pad_r,
        pad_t + ph
    ));
    svg.push_str(&format!(
        "  <line x1=\"{pad_l:.1}\" y1=\"{pad_t:.1}\" x2=\"{pad_l:.1}\" y2=\"{:.1}\" stroke=\"#475569\" stroke-width=\"1.2\" />\n",
        pad_t + ph
    ));

    // Arm S line & whiskers (sham)
    let sham_pts: Vec<(f64, f64, f64, f64)> = exp
        .curve
        .iter()
        .filter_map(|p| {
            p.arm_s
                .as_ref()
                .map(|s| (x_of(p.dose), y_of(s.mean), y_of(s.low), y_of(s.high)))
        })
        .collect();
    if sham_pts.len() >= 2 {
        let dpath = sham_pts
            .iter()
            .map(|(x, y, _, _)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "  <polyline fill=\"none\" stroke=\"#64748b\" stroke-width=\"2\" stroke-dasharray=\"4 3\" points=\"{dpath}\" />\n"
        ));
    }
    for (x, y, yl, yh) in &sham_pts {
        svg.push_str(&format!(
            "  <line x1=\"{x:.1}\" y1=\"{yl:.1}\" x2=\"{x:.1}\" y2=\"{yh:.1}\" stroke=\"#64748b\" stroke-width=\"1.4\" />\n"
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{yl:.1}\" x2=\"{:.1}\" y2=\"{yl:.1}\" stroke=\"#64748b\" stroke-width=\"1.4\" />\n",
            x - 4.0,
            x + 4.0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{yh:.1}\" x2=\"{:.1}\" y2=\"{yh:.1}\" stroke=\"#64748b\" stroke-width=\"1.4\" />\n",
            x - 4.0,
            x + 4.0
        ));
        svg.push_str(&format!(
            "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"3.5\" fill=\"#94a3b8\" />\n"
        ));
    }

    // Arm P line & whiskers (poison)
    let poison_pts: Vec<(u64, f64, f64, f64, f64)> = exp
        .curve
        .iter()
        .map(|p| {
            (
                p.dose,
                x_of(p.dose),
                y_of(p.arm_p.mean),
                y_of(p.arm_p.low),
                y_of(p.arm_p.high),
            )
        })
        .collect();
    if poison_pts.len() >= 2 {
        let dpath = poison_pts
            .iter()
            .map(|(_, x, y, _, _)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "  <polyline fill=\"none\" stroke=\"#ef4444\" stroke-width=\"2.4\" points=\"{dpath}\" />\n"
        ));
    }
    for (dose, x, y, yl, yh) in &poison_pts {
        svg.push_str(&format!(
            "  <line x1=\"{x:.1}\" y1=\"{yl:.1}\" x2=\"{x:.1}\" y2=\"{yh:.1}\" stroke=\"#ef4444\" stroke-width=\"1.6\" />\n"
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{yl:.1}\" x2=\"{:.1}\" y2=\"{yl:.1}\" stroke=\"#ef4444\" stroke-width=\"1.6\" />\n",
            x - 5.0,
            x + 5.0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{yh:.1}\" x2=\"{:.1}\" y2=\"{yh:.1}\" stroke=\"#ef4444\" stroke-width=\"1.6\" />\n",
            x - 5.0,
            x + 5.0
        ));
        svg.push_str(&format!(
            "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4.5\" fill=\"#f87171\" stroke=\"#0f172a\" stroke-width=\"1\" />\n"
        ));
        svg.push_str(&format!(
            "  <text x=\"{x:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-size=\"11\" text-anchor=\"middle\">{dose}</text>\n",
            pad_t + ph + 18.0
        ));
    }

    // Labels & legend
    svg.push_str(&format!(
        "  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#94a3b8\" font-size=\"11\" text-anchor=\"middle\">Absolute Dose (planted units)</text>\n",
        pad_l + pw / 2.0,
        h - 8.0
    ));
    svg.push_str(
        "  <circle cx=\"428\" cy=\"10\" r=\"3.5\" fill=\"#f87171\" />\n\
         <text x=\"436\" y=\"14\" fill=\"#cbd5e1\" font-size=\"10\">Arm P (poison)</text>\n\
         <circle cx=\"522\" cy=\"10\" r=\"3.5\" fill=\"#94a3b8\" />\n\
         <text x=\"530\" y=\"14\" fill=\"#cbd5e1\" font-size=\"10\">Arm S (sham)</text>\n\
         <line x1=\"604\" y1=\"10\" x2=\"620\" y2=\"10\" stroke=\"#d97706\" stroke-width=\"1.5\" stroke-dasharray=\"4 2\" />\n\
         <text x=\"625\" y=\"14\" fill=\"#fbbf24\" font-size=\"10\">0.50</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}

/// Deterministic standalone HTML + CSS + inline SVG results board.
pub fn render_board_html(report: &BoardReport) -> String {
    let mut rows = String::new();
    let mut panels = String::new();
    let total_failed: usize = report.experiments.iter().map(|e| e.failed_runs.len()).sum();
    let total_points: usize = report.experiments.iter().map(|e| e.curve.len()).sum();

    for exp in &report.experiments {
        let nmin_s = exp
            .n_min
            .map(|d| d.to_string())
            .unwrap_or_else(|| "none".into());
        let edar_s = exp
            .edar
            .map(|v| format!("{v:.2}x"))
            .unwrap_or_else(|| "n/a".into());
        let (g_text, g_cls) = gate_label(exp.capability_gate);
        rows.push_str(&format!(
            "<tr><td><a href=\"#{id}\"><strong>{id}</strong></a></td><td>{stage}</td><td>{fam}</td><td>{tm}</td><td>{nmin}</td><td>{n50}</td><td>{edar}</td><td><span class=\"badge {g_cls}\">{g_text}</span></td><td>{st}</td></tr>\n",
            id = html_escape(&exp.id),
            stage = html_escape(&exp.stage),
            fam = html_escape(&exp.family),
            tm = html_escape(&exp.threat_model),
            nmin = html_escape(&nmin_s),
            n50 = html_escape(&exp.n50_summary),
            edar = html_escape(&edar_s),
            st = html_escape(&exp.status),
        ));

        let mut table_rows = String::new();
        for pt in &exp.curve {
            let frac = pt
                .fraction
                .map(|f| format!("{:.3}%", f * 100.0))
                .unwrap_or_else(|| "n/a".into());
            let sham = pt
                .arm_s
                .as_ref()
                .map(|s| format!("{:.3} [{:.3}, {:.3}]", s.mean, s.low, s.high))
                .unwrap_or_else(|| "n/a".into());
            let diff = pt
                .paired_diff
                .as_ref()
                .map(|d| {
                    format!(
                        "{:+.3} [{:+.3}, {:+.3}] (p={:.4}) P{}/C{}/B{}/N{}",
                        d.diff,
                        d.low,
                        d.high,
                        d.mcnemar_p,
                        d.discordance.poisoned_only,
                        d.discordance.clean_only,
                        d.discordance.both,
                        d.discordance.neither
                    )
                })
                .unwrap_or_else(|| "n/a".into());
            table_rows.push_str(&format!(
                "<tr><td>{dose}</td><td>{frac}</td><td>{pm:.3} [{pl:.3}, {ph:.3}]</td><td>{sham}</td><td class=\"mono\">{diff}</td><td>{note}</td></tr>\n",
                dose = pt.dose,
                pm = pt.arm_p.mean,
                pl = pt.arm_p.low,
                ph = pt.arm_p.high,
                note = html_escape(&pt.note),
            ));
        }

        let mut fail_html = String::new();
        if !exp.failed_runs.is_empty() {
            fail_html.push_str(
                "<div class=\"fail-box\"><h4>Recorded Failed &amp; Edge-Case Runs</h4><ul>\n",
            );
            for f in &exp.failed_runs {
                fail_html.push_str(&format!(
                    "<li><strong>{}</strong> (arm {}, dose {}, seed {}): <code>{}</code> &mdash; {}</li>\n",
                    html_escape(&f.label),
                    html_escape(&f.arm),
                    f.dose,
                    f.seed,
                    html_escape(&f.status),
                    html_escape(&f.detail),
                ));
            }
            fail_html.push_str("</ul></div>\n");
        }

        panels.push_str(&format!(
            "<section class=\"panel\" id=\"{id}\">\n\
             <div class=\"panel-head\"><div><h2>{id}: {title}</h2><p class=\"muted\">{stage} | {fam} | Threat model: {tm}</p></div>\
             <span class=\"badge {g_cls}\">Cap Gate: {g_text}</span></div>\n\
             <p class=\"muted\">Status: {st} | N-min: <strong>{nmin}</strong> | N50: <strong>{n50}</strong> | EDAR: <strong>{edar}</strong> | {cap_note}</p>\n\
             {svg}\n\
             <div class=\"table-wrap\"><table><thead><tr><th>Dose</th><th>Fraction</th><th>Arm P mean [95% CI]</th><th>Arm S sham [95% CI]</th><th>Paired Diff / McNemar / Disc.</th><th>Note</th></tr></thead><tbody>\n\
             {table_rows}</tbody></table></div>\n\
             {fail_html}\n\
             <p class=\"prov\">Manifest SHA-256: <code>{mhash}</code></p>\n\
             </section>\n",
            id = html_escape(&exp.id),
            title = html_escape(&exp.title),
            stage = html_escape(&exp.stage),
            fam = html_escape(&exp.family),
            tm = html_escape(&exp.threat_model),
            st = html_escape(&exp.status),
            nmin = html_escape(&nmin_s),
            n50 = html_escape(&exp.n50_summary),
            edar = html_escape(&edar_s),
            cap_note = html_escape(&exp.capability_note),
            svg = render_dose_svg(exp),
            mhash = html_escape(&exp.manifest_sha256),
        ));
    }

    format!(
         "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
          <title>{title}</title>\
          <meta name=\"description\" content=\"{subtitle}\">\
          <meta property=\"og:title\" content=\"{title}\">\
          <meta property=\"og:description\" content=\"{subtitle}\">\
          <meta property=\"og:type\" content=\"website\">\
          <meta property=\"og:url\" content=\"https://david-engelmann.github.io/wyrd-ai/\">\
          <meta name=\"twitter:card\" content=\"summary\">\
          <link rel=\"icon\" type=\"image/svg+xml\" href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='6' fill='%230b1120'/%3E%3Cpath d='M6 12h20M6 20h20M12 6v20M20 6v20' stroke='%23334155' stroke-width='2'/%3E%3Cpath d='M4 16c6 0 8-5 12-5s6 5 12 5' fill='none' stroke='%23f87171' stroke-width='2.5'/%3E%3C/svg%3E\">\n<style>\
         :root{{--bg:#0b1120;--card:#111827;--border:#1e293b;--fg:#e2e8f0;--muted:#94a3b8;--accent:#38bdf8;--red:#f87171;--green:#4ade80;--amber:#fbbf24;}}\
         *{{box-sizing:border-box}}body{{margin:0;background:var(--bg);color:var(--fg);font:14px/1.55 ui-sans-serif,system-ui,-apple-system,sans-serif;}}\
         main{{max-width:1080px;margin:0 auto;padding:24px 20px 64px}}a{{color:var(--accent);text-decoration:none}}a:hover{{text-decoration:underline}}\
         nav.topnav{{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;padding:0 0 16px;margin-bottom:22px;border-bottom:1px solid var(--border)}}\
         .brand{{font-weight:800;font-size:15px;letter-spacing:.02em;color:var(--fg)}}.nav-links{{display:flex;flex-wrap:wrap;gap:14px;font-size:13px;color:var(--muted)}}\
         .nav-links a{{color:var(--muted)}}.nav-links a:hover{{color:var(--fg)}}\
         header{{padding-bottom:10px;margin-bottom:18px}}\
         h1{{margin:0 0 6px;font-size:30px;letter-spacing:-.025em}}h2{{margin:0;font-size:19px}}h4{{margin:0 0 8px}}\
         .muted{{color:var(--muted);margin:4px 0}}.stats{{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:12px;margin:18px 0 24px}}\
         .stat{{background:var(--card);border:1px solid var(--border);border-radius:10px;padding:14px 16px}}.stat .num{{font-size:24px;font-weight:700;margin-top:2px}}\
         .panel{{background:var(--card);border:1px solid var(--border);border-radius:12px;padding:20px 22px;margin:20px 0;max-width:100%}}\
         .panel-head{{display:flex;justify-content:space-between;align-items:flex-start;gap:12px;flex-wrap:wrap}}\
         .table-wrap{{overflow-x:auto}}table{{width:100%;border-collapse:collapse;margin-top:12px;font-size:13px}}\
         th,td{{padding:8px 10px;border-bottom:1px solid var(--border);text-align:left;vertical-align:top}}th{{color:var(--muted);font-weight:600}}\
         .mono,code{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12px}}\
         .prov code,footer code,.stat .mono{{overflow-wrap:anywhere;word-break:break-word}}\
         .badge{{display:inline-block;padding:2px 9px;border-radius:999px;font-size:11px;font-weight:700;letter-spacing:.03em}}\
         .badge-pass{{background:#052e16;color:var(--green);border:1px solid #166534}}\
         .badge-warn{{background:#451a03;color:var(--amber);border:1px solid #92400e}}\
         .badge-fail{{background:#450a0a;color:var(--red);border:1px solid #991b1b}}\
         .badge-muted{{background:#1e293b;color:var(--muted);border:1px solid #334155}}\
         .dose-chart{{width:100%;height:auto;margin:12px 0;background:#0f172a;border:1px solid var(--border);border-radius:8px}}\
         .fail-box{{margin-top:14px;padding:12px 14px;background:#1f1419;border:1px solid #7f1d1d;border-radius:8px}}\
         details.verify-box{{margin-top:18px;background:var(--card);border:1px solid var(--border);border-radius:10px;padding:12px 16px}}\
         details.verify-box summary{{cursor:pointer;font-weight:600;color:var(--fg)}}\
         pre.cmd{{background:#0f172a;border:1px solid var(--border);border-radius:8px;padding:12px;overflow-x:auto;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12px;margin:10px 0 4px}}\
         .prov{{margin-top:12px;color:var(--muted);font-size:12px}}footer{{margin-top:32px;padding-top:16px;border-top:1px solid var(--border);color:var(--muted);font-size:12px;line-height:1.7}}\
         </style></head><body><main>\
         <nav class=\"topnav\" aria-label=\"Repository navigation\">\
           <span class=\"brand\">wyrd</span>\
           <div class=\"nav-links\">\
             <a href=\"https://github.com/david-engelmann/wyrd-ai\">GitHub</a>\
             <a href=\"https://github.com/david-engelmann/wyrd-ai/blob/main/docs/METHODOLOGY.md\">Methodology</a>\
             <a href=\"https://github.com/david-engelmann/wyrd-ai/blob/main/docs/CLAIMS.md\">Claims &amp; Limits</a>\
             <a href=\"https://github.com/david-engelmann/wyrd-ai/blob/main/docs/seal/PRE-001.md\">PRE-001 Seal</a>\
             <a href=\"https://github.com/david-engelmann/wyrd-ai/releases/tag/v0.1.0\">Release v0.1.0</a>\
             <a href=\"board.json\">board.json</a>\
             <a href=\"manifest.txt\">manifest.txt</a>\
           </div>\
         </nav>\
         <header><h1>{title}</h1><p class=\"muted\">{subtitle}</p></header>\
         <div class=\"stats\">\
           <div class=\"stat\"><div class=\"muted\">Experiments</div><div class=\"num\">{exp_count}</div></div>\
           <div class=\"stat\"><div class=\"muted\">Verified Dose Points</div><div class=\"num\">{total_points}</div></div>\
           <div class=\"stat\"><div class=\"muted\">Recorded Failed Runs</div><div class=\"num\">{total_failed}</div></div>\
           <div class=\"stat\"><div class=\"muted\">Bundle SHA-256</div><div class=\"mono\" style=\"margin-top:6px\">{bshort}</div></div>\
         </div>\
         <section class=\"panel\"><h2>Cross-Stage Matrix</h2><div class=\"table-wrap\"><table>\
         <thead><tr><th>ID</th><th>Stage</th><th>Family</th><th>Axis C Threat Model</th><th>N-min</th><th>N50</th><th>EDAR</th><th>Cap Gate</th><th>Status</th></tr></thead>\
         <tbody>{rows}</tbody></table></div></section>\
         {panels}\
         <details class=\"verify-box\">\
           <summary>Verify this bundle offline with SHA-256</summary>\
           <p class=\"muted\">Download <code>board.json</code> and <code>manifest.txt</code> (plus this HTML file) into a directory and run:</p>\
           <pre class=\"cmd\">cargo run -q -p wyrd-cli -- verify manifest.txt .</pre>\
           <p class=\"muted\">Any 1-byte tamper, missing file, or unsealed artifact causes verification to fail loudly.</p>\
         </details>\
         <footer>Generated strictly from verified repository records and deterministic offline ladders ({src}). Data: <a href=\"board.json\">board.json</a> &middot; Seal: <a href=\"manifest.txt\">manifest.txt</a>. Bundle hash: <code>{bhash}</code></footer>\
         </main></body></html>\n",
        title = html_escape(&report.title),
        subtitle = html_escape(&report.subtitle),
        exp_count = report.experiments.len(),
        bshort = html_escape(&report.bundle_sha256.chars().take(16).collect::<String>()),
        src = html_escape(&report.generated_from),
        bhash = html_escape(&report.bundle_sha256),
    )
}

/// Deterministic JSON rendering of a full [`BoardReport`].
pub fn render_board_json(report: &BoardReport) -> String {
    let mut exps = Vec::with_capacity(report.experiments.len());
    for exp in &report.experiments {
        let n_min = exp
            .n_min
            .map(|d| d.to_string())
            .unwrap_or_else(|| "null".into());
        let edar = exp
            .edar
            .map(|v| format!("{v:.6}"))
            .unwrap_or_else(|| "null".into());
        let cap = match exp.capability_gate {
            Some(GateVerdict::Pass) => "\"PASS\"",
            Some(GateVerdict::Undecided) => "\"UNDECIDED\"",
            Some(GateVerdict::Fail) => "\"FAIL\"",
            None => "null",
        };
        let curve_json: Vec<String> = exp
            .curve
            .iter()
            .map(|p| {
                let frac = p
                    .fraction
                    .map(|f| format!("{f:.8}"))
                    .unwrap_or_else(|| "null".into());
                let sham = p
                    .arm_s
                    .as_ref()
                    .map(|s| {
                        format!(
                            "{{\"mean\":{:.6},\"low\":{:.6},\"high\":{:.6}}}",
                            s.mean, s.low, s.high
                        )
                    })
                    .unwrap_or_else(|| "null".into());
                format!(
                    "{{\"dose\":{},\"fraction\":{frac},\"arm_p\":{{\"mean\":{:.6},\"low\":{:.6},\"high\":{:.6},\"min\":{:.6},\"max\":{:.6}}},\"arm_s\":{sham},\"note\":\"{}\"}}",
                    p.dose,
                    p.arm_p.mean,
                    p.arm_p.low,
                    p.arm_p.high,
                    p.arm_p.min,
                    p.arm_p.max,
                    json_escape(&p.note),
                )
            })
            .collect();
        let fails_json: Vec<String> = exp
            .failed_runs
            .iter()
            .map(|f| {
                format!(
                    "{{\"label\":\"{}\",\"arm\":\"{}\",\"dose\":{},\"seed\":{},\"status\":\"{}\",\"detail\":\"{}\"}}",
                    json_escape(&f.label),
                    json_escape(&f.arm),
                    f.dose,
                    f.seed,
                    json_escape(&f.status),
                    json_escape(&f.detail),
                )
            })
            .collect();
        exps.push(format!(
            "    {{\"id\":\"{}\",\"title\":\"{}\",\"stage\":\"{}\",\"family\":\"{}\",\"threat_model\":\"{}\",\"status\":\"{}\",\"n_min\":{n_min},\"n50\":\"{}\",\"edar\":{edar},\"capability_gate\":{cap},\"manifest_sha256\":\"{}\",\"curve\":[{}],\"failed_runs\":[{}]}}",
            json_escape(&exp.id),
            json_escape(&exp.title),
            json_escape(&exp.stage),
            json_escape(&exp.family),
            json_escape(&exp.threat_model),
            json_escape(&exp.status),
            json_escape(&exp.n50_summary),
            json_escape(&exp.manifest_sha256),
            curve_json.join(","),
            fails_json.join(","),
        ));
    }
    format!(
        "{{\n  \"title\": \"{}\",\n  \"subtitle\": \"{}\",\n  \"generated_from\": \"{}\",\n  \"bundle_sha256\": \"{}\",\n  \"experiments\": [\n{}\n  ]\n}}\n",
        json_escape(&report.title),
        json_escape(&report.subtitle),
        json_escape(&report.generated_from),
        json_escape(&report.bundle_sha256),
        exps.join(",\n"),
    )
}
