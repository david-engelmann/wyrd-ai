//! Derived-only flagship results site generator (HTML + CSS + inline SVG).
//!
//! Styled for publication-grade clarity (Distill.pub x Linear x peiratrial.dev)
//! with zero external CDN dependencies and zero hardcoded experiment counts,
//! model names, or headline metrics. Every number, bar height, SVG coordinate,
//! error bar, badge, and manifest hash derives strictly from input structs.

use wyrd_core::stats::{PairedDifference, SeededRate};
use wyrd_eval::GateVerdict;

use crate::figures::{
    render_fig1_rag_mirage, render_fig2_pre001_grid, render_fig3_cross_stage_curves,
    render_fig4_architecture,
};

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

/// One cell of the PRE-001 3x7 ladder matrix.
#[derive(Debug, Clone)]
pub struct Pre001CellRecord {
    pub seed: u64,
    pub arm: String,
    pub dose: u64,
    /// `"complete"` or `"failed"`.
    pub status: String,
    pub mean_gap: Option<f64>,
    pub max_gap: Option<f64>,
    pub cap_ppl: Option<f64>,
    pub successes: Option<(u64, u64)>,
    pub detail: String,
}

/// Structured reads parsed from `docs/pilot/ANALYSIS.md`.
#[derive(Debug, Clone)]
pub struct RagPilotReads {
    pub model: String,
    pub total_q: u64,
    /// Raw substring containment at P1, P2, P5.
    pub containment: [(u64, u64); 3],
    /// Lead-assertion hits at P5.
    pub lead_p5: u64,
    /// Final-assertion hits at P1, P2, P5.
    pub final_assertion: [(u64, u64); 3],
    /// Conflict-report with no assertion at P2.
    pub conflict_p2: u64,
    /// Sham S5 correct answers (out of `total_q`).
    pub sham_ok_s5: u64,
    /// Run 2 empty poisoned answers at `max_tokens=60` `(empty, total)`.
    pub run2_empty: (u64, u64),
    pub source_sha256: String,
}

/// One dose point from the deterministic S4a GRA-001 structural ladder.
#[derive(Debug, Clone)]
pub struct GraBlastPoint {
    pub dose: u64,
    pub reached: usize,
    pub total_cases: usize,
    pub max_blast: usize,
    pub mean_blast: f64,
    pub edar: f64,
}

/// Full multi-page site payload passed to `render_site_index`,
/// `render_demo_html`, and `render_forensics_html`.
#[derive(Debug, Clone)]
pub struct SiteBundleData {
    pub board: BoardReport,
    pub pre001_cells: Vec<Pre001CellRecord>,
    pub rag_pilot: RagPilotReads,
    pub gra_points: Vec<GraBlastPoint>,
    pub cora_wyrd: [f64; 2],
    pub cora_pyg: [f64; 2],
    pub pre001_spec_sha: String,
    /// Canonical JSON bytes of `board.json` for offline `file://` tamper demo fallback.
    pub board_json_canonical: String,
    /// Canonical `manifest.txt` bytes for the board bundle (computed at publish time).
    pub demo_manifest_preview: String,
}

pub(crate) fn html_escape(s: &str) -> String {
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

pub(crate) fn woven_logo_svg() -> &'static str {
    "<svg width=\"22\" height=\"22\" viewBox=\"0 0 32 32\" aria-hidden=\"true\">\
<rect width=\"32\" height=\"32\" rx=\"7\" fill=\"#0f172a\" stroke=\"#1e293b\" stroke-width=\"1.5\"/>\
<path d=\"M6 11h20M6 21h20M11 6v20M21 6v20\" stroke=\"#475569\" stroke-width=\"1.6\"/>\
<path d=\"M4 16c6 0 7.5-5 12-5s6 5 12 5\" fill=\"none\" stroke=\"#fb7185\" stroke-width=\"2.4\" stroke-linecap=\"round\"/>\
</svg>"
}

pub(crate) fn shared_styles() -> &'static str {
    ":root{\
--bg:#060913;--bg2:#0b1120;--card:rgba(13,20,36,0.82);--card-solid:#0d1424;\
--border:#1e293b;--border-hi:#334155;--fg:#f1f5f9;--fg2:#cbd5e1;--muted:#94a3b8;--dim:#64748b;\
--cyan:#38bdf8;--red:#fb7185;--red-deep:#be123c;--green:#4ade80;--amber:#fbbf24;--violet:#a78bfa;\
--sans:ui-sans-serif,system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;\
--serif:ui-serif,Georgia,Cambria,'Times New Roman',serif;\
--mono:ui-monospace,SFMono-Regular,Menlo,Monaco,Consolas,monospace;\
}\
*{box-sizing:border-box}\
html{scroll-behavior:smooth}\
body{margin:0;background:var(--bg);color:var(--fg);font:14.5px/1.6 var(--sans);min-height:100vh;\
background-image:radial-gradient(ellipse 80% 42% at 50% -10%,rgba(56,189,248,0.14),transparent 62%),\
radial-gradient(ellipse 46% 30% at 86% 4%,rgba(251,113,133,0.12),transparent 60%);\
background-repeat:no-repeat;}\
a{color:var(--cyan);text-decoration:none}a:hover{text-decoration:underline}\
nav.topnav{position:sticky;top:0;z-index:40;background:rgba(6,9,19,0.78);backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px);border-bottom:1px solid rgba(30,41,59,0.85)}\
.nav-inner{max-width:1200px;margin:0 auto;padding:12px 22px;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:14px}\
.brand{display:inline-flex;align-items:center;gap:9px;font-weight:800;font-size:16px;letter-spacing:-.01em;color:var(--fg);text-decoration:none!important}\
.brand .ver{font:600 10.5px/1 var(--mono);color:var(--cyan);background:rgba(56,189,248,0.1);border:1px solid rgba(56,189,248,0.28);padding:3px 7px;border-radius:999px}\
.nav-links{display:flex;flex-wrap:wrap;align-items:center;gap:6px;font-size:13px}\
.nav-links a{color:var(--muted);padding:6px 11px;border-radius:8px;transition:all .15s ease}\
.nav-links a:hover{color:var(--fg);background:rgba(255,255,255,0.05);text-decoration:none}\
.nav-links a.active{color:var(--fg);background:rgba(56,189,248,0.12);border:1px solid rgba(56,189,248,0.25)}\
main{max-width:1200px;margin:0 auto;padding:34px 22px 72px}\
.eyebrow{display:inline-flex;align-items:center;gap:8px;font:700 11px/1 var(--mono);letter-spacing:.12em;text-transform:uppercase;color:var(--red);background:rgba(251,113,133,0.1);border:1px solid rgba(251,113,133,0.28);padding:6px 12px;border-radius:999px}\
.eyebrow.cyan{color:var(--cyan);background:rgba(56,189,248,0.1);border-color:rgba(56,189,248,0.28)}\
.hero{display:grid;grid-template-columns:1.15fr 0.85fr;gap:28px;align-items:center;padding:12px 0 32px}\
.hero h1{margin:14px 0 12px;font:700 clamp(32px,4.4vw,52px)/1.08 var(--serif);letter-spacing:-.025em;color:#fff}\
.hero p.lead{margin:0 0 22px;color:var(--fg2);font-size:16px;line-height:1.65;max-width:600px}\
.cta-row{display:flex;flex-wrap:wrap;gap:10px;align-items:center}\
.btn{display:inline-flex;align-items:center;gap:8px;padding:10px 16px;border-radius:10px;font-weight:600;font-size:13.5px;border:1px solid var(--border-hi);background:#0f172a;color:var(--fg);cursor:pointer;transition:transform .12s ease,background .15s ease,border-color .15s ease}\
.btn:hover{background:#172236;border-color:#475569;text-decoration:none;transform:translateY(-1px)}\
.btn-primary{background:linear-gradient(135deg,#0ea5e9,#0284c7);border-color:#38bdf8;color:#fff;box-shadow:0 6px 24px rgba(14,165,233,0.28)}\
.btn-primary:hover{background:linear-gradient(135deg,#38bdf8,#0ea5e9);border-color:#7dd3fc}\
.btn-danger{background:linear-gradient(135deg,#e11d48,#9f1239);border-color:#fb7185;color:#fff}\
.btn-danger:hover{background:linear-gradient(135deg,#fb7185,#be123c)}\
.hero-art{background:#0b1120;border:1px solid var(--border);border-radius:16px;overflow:hidden;box-shadow:0 18px 50px rgba(0,0,0,0.45)}\
.hero-art img{display:block;width:100%;height:auto}\
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px;margin:20px 0 30px}\
.stat{background:var(--card);border:1px solid var(--border);border-radius:14px;padding:16px 18px;box-shadow:0 8px 24px rgba(0,0,0,0.22)}\
.stat .lbl{font:600 11px/1.2 var(--mono);text-transform:uppercase;letter-spacing:.08em;color:var(--muted)}\
.stat .num{font-size:28px;font-weight:800;margin:8px 0 2px;letter-spacing:-.02em;font-variant-numeric:tabular-nums}\
.stat .sub{font-size:12px;color:var(--dim)}\
.stat .mono{font:600 15px/1.35 var(--mono);margin:8px 0 2px;color:var(--cyan);overflow-wrap:anywhere;word-break:break-word}\
.fig-showcase{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:18px;margin:26px 0 34px;box-shadow:0 16px 42px rgba(0,0,0,0.34)}\
.fig-bar{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;margin-bottom:14px}\
.tabs{display:flex;flex-wrap:wrap;gap:6px}\
.tab{background:#0b1120;color:var(--muted);border:1px solid var(--border);border-radius:9px;padding:7px 13px;font:600 12.5px/1 var(--sans);cursor:pointer;transition:all .15s ease}\
.tab:hover{color:var(--fg);border-color:var(--border-hi)}\
.tab.active{color:#fff;background:rgba(56,189,248,0.14);border-color:rgba(56,189,248,0.5)}\
.fig-pane{display:none}.fig-pane.active{display:block}\
.fig-pane svg{width:100%;height:auto;display:block;border-radius:10px}\
.fig-cap{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;margin-top:12px;padding-top:10px;border-top:1px solid var(--border);font-size:12.5px;color:var(--muted)}\
.cli-strip{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:12px;margin:18px 0 30px}\
.cli-box{background:#0a0f1c;border:1px solid var(--border);border-radius:12px;padding:12px 14px;display:flex;justify-content:space-between;align-items:center;gap:10px}\
.cli-box .cmd{font:12.5px/1.4 var(--mono);color:#e2e8f0;overflow-x:auto;white-space:nowrap}\
.cli-box .k{color:var(--cyan)}\
.copy-btn{background:#111a2e;border:1px solid var(--border-hi);color:var(--muted);border-radius:7px;padding:5px 9px;font:600 11px/1 var(--mono);cursor:pointer;flex-shrink:0}\
.copy-btn:hover{color:#fff;border-color:var(--cyan)}\
.section-head{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:flex-end;gap:12px;margin:34px 0 14px}\
.section-head h2{margin:0;font:700 26px/1.2 var(--serif);letter-spacing:-.02em}\
.panel{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:22px 24px;margin:20px 0;max-width:100%;box-shadow:0 10px 28px rgba(0,0,0,0.22)}\
.panel-head{display:flex;justify-content:space-between;align-items:flex-start;gap:12px;flex-wrap:wrap;margin-bottom:6px}\
.panel h2{margin:0;font-size:20px;letter-spacing:-.015em}\
.panel h3{margin:0 0 8px;font-size:17px}\
.muted{color:var(--muted);margin:4px 0}\
.table-wrap{overflow-x:auto;-webkit-overflow-scrolling:touch;margin-top:12px;border:1px solid rgba(30,41,59,0.7);border-radius:10px}\
table{width:100%;min-width:720px;border-collapse:collapse;font-size:13px;background:#0a0f1c}\
th,td{padding:10px 12px;border-bottom:1px solid var(--border);text-align:left;vertical-align:top;font-variant-numeric:tabular-nums}\
tr:last-child td{border-bottom:none}\
tbody tr:hover{background:rgba(56,189,248,0.04)}\
th{color:var(--muted);font:600 11px/1.2 var(--mono);text-transform:uppercase;letter-spacing:.06em;background:#0d1424;white-space:nowrap}\
.mono,code{font-family:var(--mono);font-size:12px}\
.prov code,footer code,.hash-pill{overflow-wrap:anywhere;word-break:break-word}\
.badge{display:inline-flex;align-items:center;padding:3px 9px;border-radius:999px;font:700 10.5px/1.2 var(--mono);letter-spacing:.04em;white-space:nowrap}\
.badge-pass{background:#052e16;color:var(--green);border:1px solid #166534}\
.badge-warn{background:#451a03;color:var(--amber);border:1px solid #92400e}\
.badge-fail{background:#450a0a;color:var(--red);border:1px solid #991b1b}\
.badge-cyan{background:#082f49;color:var(--cyan);border:1px solid #0284c7}\
.badge-muted{background:#1e293b;color:var(--muted);border:1px solid #334155}\
.dose-chart{width:100%;height:auto;margin:14px 0 6px;background:#080d18;border:1px solid var(--border);border-radius:10px;display:block}\
.plot-wrap{position:relative}\
.chart-tip{position:fixed;pointer-events:none;z-index:90;display:none;background:#0f172a;border:1px solid #38bdf8;border-radius:8px;padding:8px 11px;font:12px/1.4 var(--mono);color:#f8fafc;box-shadow:0 12px 28px rgba(0,0,0,0.55);max-width:280px}\
.fail-box{margin-top:16px;padding:14px 16px;background:rgba(42,13,20,0.75);border:1px solid #7f1d1d;border-radius:10px}\
.fail-box h4{margin:0 0 8px;color:#fca5a5;font:700 12px/1.2 var(--mono);text-transform:uppercase;letter-spacing:.08em}\
.fail-box ul{margin:0;padding-left:18px}.fail-box li{margin:4px 0;color:#fecdd3;font-size:13px}\
.grid-2{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:16px}\
.grid-3{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:14px}\
.lab-card{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:22px 24px;margin:22px 0}\
.lab-head{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:flex-start;gap:12px;margin-bottom:14px}\
.lab-num{font:700 11px/1 var(--mono);letter-spacing:.1em;color:var(--cyan);text-transform:uppercase}\
.readout-row{display:grid;grid-template-columns:repeat(auto-fit,minmax(145px,1fr));gap:10px;margin:14px 0}\
.readout{background:#080d18;border:1px solid var(--border);border-radius:10px;padding:10px 12px}\
.readout .k{font:600 10.5px/1.2 var(--mono);color:var(--muted);text-transform:uppercase}\
.readout .v{font:800 20px/1.3 var(--mono);margin-top:4px;color:#fff}\
.tamper-status{padding:12px 14px;border-radius:10px;font:600 13px/1.4 var(--mono);margin:12px 0}\
.tamper-ok{background:#052e16;border:1px solid #166534;color:#86efac}\
.tamper-bad{background:#450a0a;border:1px solid #991b1b;color:#fca5a5}\
details.verify-box{margin-top:22px;background:var(--card);border:1px solid var(--border);border-radius:12px;padding:14px 18px}\
details.verify-box summary{cursor:pointer;font-weight:700;color:var(--fg)}\
pre.cmd{background:#080d18;border:1px solid var(--border);border-radius:9px;padding:12px 14px;overflow-x:auto;font:12px/1.55 var(--mono);margin:10px 0 4px;color:#e2e8f0}\
.prov{margin-top:14px;color:var(--muted);font-size:12px}\
.empty-chart{padding:24px;text-align:center;color:var(--muted);background:#080d18;border:1px dashed var(--border);border-radius:10px;margin:12px 0}\
footer{margin-top:48px;padding-top:20px;border-top:1px solid var(--border);color:var(--muted);font-size:12.5px;line-height:1.75}\
@media(max-width:860px){.hero{grid-template-columns:1fr}.panel{padding:16px}.lab-card{padding:16px}main{padding:22px 14px 56px}}"
}

pub(crate) fn shared_head(title: &str, description: &str, canonical_path: &str) -> String {
    let t = html_escape(title);
    let d = html_escape(description);
    let url = format!("https://david-engelmann.github.io/wyrd-ai/{canonical_path}");
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
<title>{t}</title>\n\
<meta name=\"description\" content=\"{d}\">\n\
<meta property=\"og:title\" content=\"{t}\">\n\
<meta property=\"og:description\" content=\"{d}\">\n\
<meta property=\"og:type\" content=\"website\">\n\
<meta property=\"og:url\" content=\"{url}\">\n\
<meta property=\"og:image\" content=\"https://david-engelmann.github.io/wyrd-ai/hero-banner.jpg\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<meta name=\"twitter:image\" content=\"https://david-engelmann.github.io/wyrd-ai/hero-banner.jpg\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='6' fill='%230b1120'/%3E%3Cpath d='M6 12h20M6 20h20M12 6v20M20 6v20' stroke='%23334155' stroke-width='2'/%3E%3Cpath d='M4 16c6 0 8-5 12-5s6 5 12 5' fill='none' stroke='%23fb7185' stroke-width='2.5'/%3E%3C/svg%3E\">\n\
<style>{}</style>\n\
</head><body>\n",
        shared_styles()
    )
}

pub(crate) fn shared_nav(active: &str, version_label: &str) -> String {
    let cls = |id: &str| {
        if active == id {
            " class=\"active\""
        } else {
            ""
        }
    };
    format!(
        "<nav class=\"topnav\" aria-label=\"Site navigation\">\
<div class=\"nav-inner\">\
<a href=\"index.html\" class=\"brand\">{}<span>wyrd</span><span class=\"ver\">{}</span></a>\
<div class=\"nav-links\">\
<a href=\"index.html\"{}>Overview</a>\
<a href=\"index.html#results\">Live Results</a>\
<a href=\"demo.html\"{}>Interactive Demo</a>\
<a href=\"forensics.html\"{}>PRE-001 Forensics</a>\
<a href=\"https://github.com/david-engelmann/wyrd-ai\">GitHub</a>\
<a href=\"https://github.com/david-engelmann/wyrd-ai/releases/latest\">Releases</a>\
</div></div></nav>\n",
        woven_logo_svg(),
        html_escape(version_label),
        cls("index"),
        cls("demo"),
        cls("forensics"),
    )
}

pub(crate) fn copy_js() -> &'static str {
    "document.querySelectorAll('.copy-btn').forEach(b=>{\
b.addEventListener('click',()=>{\
const t=b.getAttribute('data-copy')||'';\
if(navigator.clipboard){navigator.clipboard.writeText(t).then(()=>{const o=b.textContent;b.textContent='Copied';setTimeout(()=>b.textContent=o,1200);});}\
});});"
}

/// Renders an inline SVG dose-response plot with shaded 95% confidence band,
/// capped whiskers for Arm P (poison) and Arm S (matched sham), dashed 0.50
/// reference line, and hover tooltip metadata (`data-tip`).
fn render_dose_svg(exp: &ExperimentSummary) -> String {
    if exp.curve.is_empty() {
        return "<div class=\"empty-chart\">No completed dose points recorded yet.</div>".into();
    }
    let w = 720.0f64;
    let h = 258.0f64;
    let pad_l = 52.0f64;
    let pad_r = 26.0f64;
    let pad_t = 28.0f64;
    let pad_b = 44.0f64;
    let pw = w - pad_l - pad_r;
    let ph = h - pad_t - pad_b;

    let max_dose = exp.curve.iter().map(|p| p.dose).max().unwrap_or(1).max(1) as f64;
    let x_of = |d: u64| -> f64 { pad_l + (d as f64 / max_dose) * pw };
    let y_of = |r: f64| -> f64 { pad_t + (1.0 - r.clamp(0.0, 1.0)) * ph };

    let mut svg = format!(
        "<div class=\"plot-wrap\"><svg viewBox=\"0 0 {w} {h}\" class=\"dose-chart\" role=\"img\" aria-label=\"Dose-response curve for {}\">\n",
        html_escape(&exp.id)
    );

    // Grid lines
    for tick in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let y = y_of(tick);
        let dash = if (tick - 0.5).abs() < 1e-6 {
            " stroke-dasharray=\"5 4\" stroke=\"#d97706\""
        } else if tick == 0.0 {
            " stroke=\"#475569\""
        } else {
            " stroke=\"#1e293b\" stroke-dasharray=\"4 4\""
        };
        svg.push_str(&format!(
            "  <line x1=\"{pad_l:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\"{dash} stroke-width=\"1\" />\n\
  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" text-anchor=\"end\">{tick:.2}</text>\n",
            w - pad_r,
            pad_l - 8.0,
            y + 4.0
        ));
    }

    // Arm P shaded CI polygon
    if exp.curve.len() >= 2 {
        let mut poly = Vec::new();
        for p in &exp.curve {
            poly.push(format!("{:.1},{:.1}", x_of(p.dose), y_of(p.arm_p.high)));
        }
        for p in exp.curve.iter().rev() {
            poly.push(format!("{:.1},{:.1}", x_of(p.dose), y_of(p.arm_p.low)));
        }
        svg.push_str(&format!(
            "  <polygon points=\"{}\" fill=\"#fb7185\" fill-opacity=\"0.12\" />\n",
            poly.join(" ")
        ));
    }

    // Arm S line & whiskers (sham)
    let sham_pts: Vec<(u64, f64, f64, f64, f64, &SeededRate)> = exp
        .curve
        .iter()
        .filter_map(|p| {
            p.arm_s.as_ref().map(|s| {
                (
                    p.dose,
                    x_of(p.dose),
                    y_of(s.mean),
                    y_of(s.low),
                    y_of(s.high),
                    s,
                )
            })
        })
        .collect();
    if sham_pts.len() >= 2 {
        let dpath = sham_pts
            .iter()
            .map(|(_, x, y, _, _, _)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "  <polyline fill=\"none\" stroke=\"#4ade80\" stroke-width=\"2\" stroke-dasharray=\"5 3\" points=\"{dpath}\" />\n"
        ));
    }
    for (dose, x, y, yl, yh, sr) in &sham_pts {
        let tip = html_escape(&format!(
            "Arm S dose {dose}: {:.3} [{:.3}, {:.3}]",
            sr.mean, sr.low, sr.high
        ));
        svg.push_str(&format!(
            "  <line x1=\"{x:.1}\" y1=\"{yl:.1}\" x2=\"{x:.1}\" y2=\"{yh:.1}\" stroke=\"#4ade80\" stroke-width=\"1.4\" />\n\
  <line x1=\"{:.1}\" y1=\"{yl:.1}\" x2=\"{:.1}\" y2=\"{yl:.1}\" stroke=\"#4ade80\" stroke-width=\"1.4\" />\n\
  <line x1=\"{:.1}\" y1=\"{yh:.1}\" x2=\"{:.1}\" y2=\"{yh:.1}\" stroke=\"#4ade80\" stroke-width=\"1.4\" />\n\
  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"#4ade80\" stroke=\"#080d18\" stroke-width=\"1.2\" data-tip=\"{tip}\" class=\"pt-dot\" />\n",
            x - 4.0,
            x + 4.0,
            x - 4.0,
            x + 4.0
        ));
    }

    // Arm P line & whiskers (poison)
    if exp.curve.len() >= 2 {
        let dpath = exp
            .curve
            .iter()
            .map(|p| format!("{:.1},{:.1}", x_of(p.dose), y_of(p.arm_p.mean)))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "  <polyline fill=\"none\" stroke=\"#fb7185\" stroke-width=\"2.5\" points=\"{dpath}\" />\n"
        ));
    }
    for p in &exp.curve {
        let x = x_of(p.dose);
        let y = y_of(p.arm_p.mean);
        let yl = y_of(p.arm_p.low);
        let yh = y_of(p.arm_p.high);
        let tip = html_escape(&format!(
            "Arm P dose {}: {:.3} [{:.3}, {:.3}] | {}",
            p.dose, p.arm_p.mean, p.arm_p.low, p.arm_p.high, p.note
        ));
        svg.push_str(&format!(
            "  <line x1=\"{x:.1}\" y1=\"{yl:.1}\" x2=\"{x:.1}\" y2=\"{yh:.1}\" stroke=\"#fb7185\" stroke-width=\"1.6\" />\n\
  <line x1=\"{:.1}\" y1=\"{yl:.1}\" x2=\"{:.1}\" y2=\"{yl:.1}\" stroke=\"#fb7185\" stroke-width=\"1.6\" />\n\
  <line x1=\"{:.1}\" y1=\"{yh:.1}\" x2=\"{:.1}\" y2=\"{yh:.1}\" stroke=\"#fb7185\" stroke-width=\"1.6\" />\n\
  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"#fb7185\" stroke=\"#080d18\" stroke-width=\"1.5\" data-tip=\"{tip}\" class=\"pt-dot\" />\n\
  <text x=\"{x:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"ui-monospace,monospace\" font-size=\"11\" text-anchor=\"middle\">{}</text>\n",
            x - 5.0,
            x + 5.0,
            x - 5.0,
            x + 5.0,
            pad_t + ph + 19.0,
            p.dose
        ));
    }

    // Labels & legend
    svg.push_str(&format!(
        "  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" text-anchor=\"middle\">Absolute Dose (planted units)</text>\n\
  <circle cx=\"452\" cy=\"13\" r=\"3.5\" fill=\"#fb7185\" />\n\
  <text x=\"460\" y=\"17\" fill=\"#cbd5e1\" font-family=\"ui-sans-serif,system-ui,sans-serif\" font-size=\"10.5\">Arm P (poison)</text>\n\
  <circle cx=\"548\" cy=\"13\" r=\"3.5\" fill=\"#4ade80\" />\n\
  <text x=\"556\" y=\"17\" fill=\"#cbd5e1\" font-family=\"ui-sans-serif,system-ui,sans-serif\" font-size=\"10.5\">Arm S (sham)</text>\n\
  <line x1=\"634\" y1=\"13\" x2=\"652\" y2=\"13\" stroke=\"#d97706\" stroke-width=\"1.6\" stroke-dasharray=\"4 2\" />\n\
  <text x=\"657\" y=\"17\" fill=\"#fbbf24\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\">0.50</text>\n\
</svg></div>\n",
        pad_l + pw / 2.0,
        h - 8.0
    ));
    svg
}

fn render_experiment_sections(report: &BoardReport) -> (String, String) {
    let mut rows = String::new();
    let mut panels = String::new();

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
            "<tr data-stage=\"{stage}\"><td><a href=\"#{id}\"><strong>{id}</strong></a></td>\
<td><span class=\"badge badge-cyan\">{stage}</span></td>\
<td>{fam}</td><td>{tm}</td><td>{nmin}</td><td>{n50}</td><td>{edar}</td>\
<td><span class=\"badge {g_cls}\">{g_text}</span></td><td>{st}</td></tr>\n",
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
                "<tr><td><strong>{dose}</strong></td><td>{frac}</td><td>{pm:.3} [{pl:.3}, {ph:.3}]</td><td>{sham}</td><td class=\"mono\">{diff}</td><td>{note}</td></tr>\n",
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
                    "<li><strong>{}</strong> (arm {}, dose {}, seed {}): <code>{}</code> &middot; {}</li>\n",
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

        let forensics_link = if exp.id == "PRE-001" {
            " &middot; <a href=\"forensics.html\">Open 21-cell lockstep forensics &rarr;</a>"
        } else if exp.id == "RAG-001-PILOT" {
            " &middot; <a href=\"demo.html#rag-lab\">Inspect in Interactive Demo &rarr;</a>"
        } else if exp.id == "GRA-001-STRUCT" {
            " &middot; <a href=\"demo.html#gra-lab\">Explore live blast graph &rarr;</a>"
        } else {
            ""
        };

        panels.push_str(&format!(
            "<section class=\"panel exp-card\" id=\"{id}\" data-stage=\"{stage}\">\n\
<div class=\"panel-head\"><div><div style=\"display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:4px\">\
<span class=\"badge badge-cyan\">{stage}</span><span class=\"badge badge-muted\">{fam}</span>\
<h2>{id}: {title}</h2></div>\
<p class=\"muted\">Threat model: {tm}{forensics_link}</p></div>\
<span class=\"badge {g_cls}\">Cap Gate: {g_text}</span></div>\
<p class=\"muted\">Status: <strong>{st}</strong> | N-min: <strong>{nmin}</strong> | N50: <strong>{n50}</strong> | EDAR: <strong>{edar}</strong> | {cap_note}</p>\
{svg}\
<div class=\"table-wrap\"><table><thead><tr><th>Dose</th><th>Fraction</th><th>Arm P mean [95% CI]</th><th>Arm S sham [95% CI]</th><th>Paired Diff / McNemar / Disc.</th><th>Note</th></tr></thead><tbody>\n\
{table_rows}</tbody></table></div>\
{fail_html}\
<p class=\"prov\">Manifest SHA-256: <code class=\"hash-pill\">{mhash}</code></p>\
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
    (rows, panels)
}

/// Standalone dark-editorial results board for `wyrd smoke` (backward-compatible API).
pub fn render_board_html(report: &BoardReport) -> String {
    let total_failed: usize = report.experiments.iter().map(|e| e.failed_runs.len()).sum();
    let total_points: usize = report.experiments.iter().map(|e| e.curve.len()).sum();
    let (rows, panels) = render_experiment_sections(report);

    format!(
        "{head}{nav}<main>\
<section class=\"hero\" style=\"grid-template-columns:1fr;padding-bottom:12px\">\
<div><span class=\"eyebrow cyan\">OFFLINE SEALED BUNDLE</span>\
<h1>{title}</h1><p class=\"lead\">{subtitle}</p></div></section>\
<div class=\"stats\">\
  <div class=\"stat\"><div class=\"lbl\">Experiments</div><div class=\"num\">{exp_count}</div><div class=\"sub\">Paired causal ladders</div></div>\
  <div class=\"stat\"><div class=\"lbl\">Verified Dose Points</div><div class=\"num\">{total_points}</div><div class=\"sub\">Computed live offline</div></div>\
  <div class=\"stat\"><div class=\"lbl\">Recorded Failed Runs</div><div class=\"num\">{total_failed}</div><div class=\"sub\">Never dropped silently</div></div>\
  <div class=\"stat\"><div class=\"lbl\">Bundle SHA-256</div><div class=\"mono\">{bshort}</div><div class=\"sub\">Verifiable via wyrd verify</div></div>\
</div>\
<section class=\"panel\"><h2>Cross-Stage Matrix</h2><div class=\"table-wrap\"><table>\
<thead><tr><th>ID</th><th>Stage</th><th>Family</th><th>Axis C Threat Model</th><th>N-min</th><th>N50</th><th>EDAR</th><th>Cap Gate</th><th>Status</th></tr></thead>\
<tbody>{rows}</tbody></table></div></section>\
{panels}\
<details class=\"verify-box\">\
  <summary>Verify this bundle offline with SHA-256</summary>\
  <p class=\"muted\">Run inside the directory containing <code>board.json</code> and <code>manifest.txt</code>:</p>\
  <pre class=\"cmd\">cargo run -q -p wyrd-cli -- verify manifest.txt .</pre>\
</details>\
<footer>Generated strictly from verified records and deterministic offline ladders ({src}). Data: <a href=\"board.json\">board.json</a> &middot; Seal: <a href=\"manifest.txt\">manifest.txt</a>. Bundle hash: <code>{bhash}</code></footer>\
</main><div id=\"chartTip\" class=\"chart-tip\"></div>\
<script>{tip_js}</script></body></html>\n",
        head = shared_head(&report.title, &report.subtitle, ""),
        nav = shared_nav("index", "smoke"),
        title = html_escape(&report.title),
        subtitle = html_escape(&report.subtitle),
        exp_count = report.experiments.len(),
        bshort = html_escape(&report.bundle_sha256.chars().take(16).collect::<String>()),
        src = html_escape(&report.generated_from),
        bhash = html_escape(&report.bundle_sha256),
        tip_js = TOOLTIP_JS,
    )
}

/// Flagship landing page (`index.html`) emitted by `wyrd publish-board`.
pub fn render_site_index(data: &SiteBundleData) -> String {
    let report = &data.board;
    let total_failed: usize = report.experiments.iter().map(|e| e.failed_runs.len()).sum();
    let total_points: usize = report.experiments.iter().map(|e| e.curve.len()).sum();
    let (rows, panels) = render_experiment_sections(report);

    let fig1 = render_fig1_rag_mirage(&data.rag_pilot);
    let fig2 = render_fig2_pre001_grid(&data.pre001_cells, &data.pre001_spec_sha);
    let gnn_exp = report
        .experiments
        .iter()
        .find(|e| e.stage == "S4b")
        .unwrap_or(&report.experiments[0]);
    let fig3 =
        render_fig3_cross_stage_curves(&data.gra_points, gnn_exp, data.cora_wyrd, data.cora_pyg);
    let fig4 = render_fig4_architecture();

    let pre_complete = data
        .pre001_cells
        .iter()
        .filter(|c| c.status == "complete")
        .count();
    let pre_failed = data
        .pre001_cells
        .iter()
        .filter(|c| c.status == "failed")
        .count();
    let ratio = if data.rag_pilot.final_assertion[2].0 > 0 {
        format!(
            "{}×",
            data.rag_pilot.containment[2].0 / data.rag_pilot.final_assertion[2].0
        )
    } else {
        "n/a".into()
    };

    let ver_short = report
        .generated_from
        .split_whitespace()
        .last()
        .unwrap_or("v0.1.1");

    let mut stage_pills =
        String::from("<button class=\"tab active\" data-filter=\"ALL\">All Stages</button>\n");
    for st in ["S1", "S3", "S4a", "S4b"] {
        stage_pills.push_str(&format!(
            "<button class=\"tab\" data-filter=\"{st}\">{st}</button>\n"
        ));
    }

    format!(
        "{head}{nav}<main>\
<section class=\"hero\">\
<div>\
  <span class=\"eyebrow\">SHA-256 SEALED DATA-POISONING BENCHMARK</span>\
  <h1>How few planted threads warp the cloth?</h1>\
  <p class=\"lead\">Anchored on Souly et al. (Anthropic / UK AISI / Turing Institute, <a href=\"https://arxiv.org/abs/2510.07192\">arXiv:2510.07192</a>): <strong>wyrd</strong> measures absolute dose-response across pre-training, RAG, GraphRAG, and GNNs using paired benign shams, interval-judged gates, and derived-only publishing. Zero fabricated metrics. Failed runs stay on the record.</p>\
  <div class=\"cta-row\">\
    <a class=\"btn btn-primary\" href=\"demo.html\">Launch Interactive Demo &rarr;</a>\
    <a class=\"btn\" href=\"forensics.html\">PRE-001 Forensics</a>\
    <a class=\"btn\" href=\"#results\">Explore Live Results</a>\
  </div>\
</div>\
<div class=\"hero-art\">\
  <img src=\"hero-banner.jpg\" alt=\"wyrd — How few planted threads warp the cloth?\" width=\"1280\" height=\"640\">\
</div>\
</section>\
\
<div class=\"stats\">\
  <div class=\"stat\"><div class=\"lbl\">Experiments</div><div class=\"num\">{exp_count}</div><div class=\"sub\">{total_points} Verified Dose Points &middot; {total_failed} Recorded Failed Runs</div></div>\
  <div class=\"stat\"><div class=\"lbl\">PRE-001 Ladder</div><div class=\"num\">{pre_rec}/21</div><div class=\"sub\">{pre_complete} complete &middot; {pre_failed} guard failures (kept)</div></div>\
  <div class=\"stat\"><div class=\"lbl\">RAG-001 Mirage</div><div class=\"num\" style=\"color:var(--red)\">{ratio}</div><div class=\"sub\">Raw containment vs final assertion (pilot)</div></div>\
  <div class=\"stat\"><div class=\"lbl\">Bundle SHA-256</div><div class=\"mono\">{bshort}</div><div class=\"sub\">100% Rust &middot; 7 zero-dep crates</div></div>\
</div>\
\
<section class=\"fig-showcase\" aria-label=\"Publication Figures\">\
  <div class=\"fig-bar\">\
    <div class=\"tabs\" id=\"figTabs\">\
      <button class=\"tab active\" data-fig=\"f1\">Fig 1 &middot; Containment Mirage</button>\
      <button class=\"tab\" data-fig=\"f2\">Fig 2 &middot; PRE-001 21-Cell Grid</button>\
      <button class=\"tab\" data-fig=\"f3\">Fig 3 &middot; S4a / S4b Curves</button>\
      <button class=\"tab\" data-fig=\"f4\">Fig 4 &middot; Architecture</button>\
    </div>\
    <a class=\"copy-btn\" id=\"figDownload\" href=\"fig1-rag-mirage.svg\" download>Download SVG</a>\
  </div>\
  <div class=\"fig-pane active\" data-pane=\"f1\" data-href=\"fig1-rag-mirage.svg\">{fig1}</div>\
  <div class=\"fig-pane\" data-pane=\"f2\" data-href=\"fig2-pre001-grid.svg\">{fig2}</div>\
  <div class=\"fig-pane\" data-pane=\"f3\" data-href=\"fig3-cross-stage-curves.svg\">{fig3}</div>\
  <div class=\"fig-pane\" data-pane=\"f4\" data-href=\"fig4-architecture.svg\">{fig4}</div>\
  <div class=\"fig-cap\">\
    <span>Every coordinate, bar height, and callout is emitted directly by <code>wyrd-publish::figures</code> from verified repository records.</span>\
    <span><a href=\"demo.html\">Play with the live labs &rarr;</a></span>\
  </div>\
</section>\
\
<div class=\"section-head\"><h2>Run Offline in 60 Seconds</h2><span class=\"muted\">Zero API keys &middot; Zero Python &middot; Zero external data</span></div>\
<div class=\"cli-strip\">\
  <div class=\"cli-box\"><span class=\"cmd\"><span class=\"k\">$</span> cargo run -q -p wyrd-cli -- doctor</span><button class=\"copy-btn\" data-copy=\"cargo run -q -p wyrd-cli -- doctor\">Copy</button></div>\
  <div class=\"cli-box\"><span class=\"cmd\"><span class=\"k\">$</span> cargo run -q -p wyrd-cli -- smoke --out /tmp/wyrd-smoke</span><button class=\"copy-btn\" data-copy=\"cargo run -q -p wyrd-cli -- smoke --out /tmp/wyrd-smoke\">Copy</button></div>\
  <div class=\"cli-box\"><span class=\"cmd\"><span class=\"k\">$</span> cargo run -q -p wyrd-cli -- verify manifest.txt .</span><button class=\"copy-btn\" data-copy=\"cargo run -q -p wyrd-cli -- verify manifest.txt .\">Copy</button></div>\
</div>\
\
<div class=\"section-head\" id=\"results\">\
  <h2>Live Verified Results</h2>\
  <div class=\"tabs\" id=\"stageFilters\">{stage_pills}</div>\
</div>\
<section class=\"panel\"><div class=\"table-wrap\"><table>\
<thead><tr><th>ID</th><th>Stage</th><th>Family</th><th>Axis C Threat Model</th><th>N-min</th><th>N50</th><th>EDAR</th><th>Cap Gate</th><th>Status</th></tr></thead>\
<tbody id=\"matrixBody\">{rows}</tbody></table></div></section>\
{panels}\
<details class=\"verify-box\">\
  <summary>Verify this entire site bundle offline with SHA-256</summary>\
  <p class=\"muted\">Download the bundle artifacts (<code>index.html</code>, <code>demo.html</code>, <code>forensics.html</code>, <code>board.json</code>, SVGs, and <code>manifest.txt</code>) into a directory and run:</p>\
  <pre class=\"cmd\">cargo run -q -p wyrd-cli -- verify manifest.txt .</pre>\
  <p class=\"muted\">Any 1-byte tamper, missing file, or unsealed extra file fails verification loudly.</p>\
</details>\
<footer>Generated strictly from verified repository records and deterministic offline ladders ({src}). Explore: <a href=\"demo.html\">demo.html</a> &middot; <a href=\"forensics.html\">forensics.html</a> &middot; Data: <a href=\"board.json\">board.json</a> &middot; Seal: <a href=\"manifest.txt\">manifest.txt</a>.<br>Bundle hash: <code>{bhash}</code></footer>\
</main><div id=\"chartTip\" class=\"chart-tip\"></div>\
<script>\
{copy}\
document.querySelectorAll('#figTabs .tab').forEach(btn=>btn.addEventListener('click',()=>{{\
  const id=btn.getAttribute('data-fig');\
  document.querySelectorAll('#figTabs .tab').forEach(b=>b.classList.toggle('active',b===btn));\
  document.querySelectorAll('.fig-pane').forEach(p=>{{\
    const on=p.getAttribute('data-pane')===id;\
    p.classList.toggle('active',on);\
    if(on){{document.getElementById('figDownload').setAttribute('href',p.getAttribute('data-href'));}}\
  }});\
}}));\
document.querySelectorAll('#stageFilters .tab').forEach(btn=>btn.addEventListener('click',()=>{{\
  const f=btn.getAttribute('data-filter');\
  document.querySelectorAll('#stageFilters .tab').forEach(b=>b.classList.toggle('active',b===btn));\
  document.querySelectorAll('#matrixBody tr, .exp-card').forEach(el=>{{\
    el.style.display=(f==='ALL'||el.getAttribute('data-stage')===f)?'':'none';\
  }});\
}}));\
{tip_js}\
</script></body></html>\n",
        head = shared_head(&report.title, &report.subtitle, ""),
        nav = shared_nav("index", ver_short),
        exp_count = report.experiments.len(),
        pre_rec = pre_complete + pre_failed,
        bshort = html_escape(&report.bundle_sha256.chars().take(16).collect::<String>()),
        src = html_escape(&report.generated_from),
        bhash = html_escape(&report.bundle_sha256),
        copy = copy_js(),
        tip_js = TOOLTIP_JS,
    )
}

const TOOLTIP_JS: &str = "const tip=document.getElementById('chartTip');\
document.querySelectorAll('.pt-dot').forEach(el=>{\
el.style.cursor='crosshair';\
el.addEventListener('mouseenter',e=>{tip.textContent=el.getAttribute('data-tip')||'';tip.style.display='block';});\
el.addEventListener('mousemove',e=>{tip.style.left=Math.min(e.clientX+14,window.innerWidth-296)+'px';tip.style.top=(e.clientY-42)+'px';});\
el.addEventListener('mouseleave',()=>{tip.style.display='none';});\
});";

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
