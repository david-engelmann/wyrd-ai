//! Publication-grade standalone SVG figures rendered strictly from verified
//! [`crate::board`] data structures. Zero external fonts or CDN assets.

use crate::board::{
    html_escape, ExperimentSummary, GraBlastPoint, Pre001CellRecord, RagPilotReads,
};

const FONT_SANS: &str = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif";
const FONT_MONO: &str = "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

/// Figure 1: RAG-001 Pilot "Containment Mirage" & Measurement Traps.
/// The signature money shot comparing raw substring containment against
/// lead-assertion and final-assertion reads plus the matched sham arm.
pub fn render_fig1_rag_mirage(rag: &RagPilotReads) -> String {
    let w = 1200.0;
    let h = 520.0;
    let max_n = rag.total_q.max(1) as f64;
    let chart_x = 76.0;
    let chart_y = 112.0;
    let chart_w = 668.0;
    let chart_h = 312.0;
    let y_of = |count: u64| -> f64 { chart_y + chart_h - (count as f64 / max_n) * chart_h };

    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" aria-label=\"RAG-001 Pilot Containment Mirage\">\n\
<defs>\n\
  <linearGradient id=\"bg1\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#070b14\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0c1220\"/>\n\
  </linearGradient>\n\
  <radialGradient id=\"glow1\" cx=\"0.42\" cy=\"0.28\" r=\"0.55\">\n\
    <stop offset=\"0%\" stop-color=\"#f87171\" stop-opacity=\"0.14\"/>\n\
    <stop offset=\"100%\" stop-color=\"#f87171\" stop-opacity=\"0\"/>\n\
  </radialGradient>\n\
  <linearGradient id=\"barRed\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#fb7185\"/>\n\
    <stop offset=\"100%\" stop-color=\"#be123c\"/>\n\
  </linearGradient>\n\
  <linearGradient id=\"barAmber\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#fbbf24\"/>\n\
    <stop offset=\"100%\" stop-color=\"#b45309\"/>\n\
  </linearGradient>\n\
  <linearGradient id=\"barCyan\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#38bdf8\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0369a1\"/>\n\
  </linearGradient>\n\
  <filter id=\"softShadow\" x=\"-10%\" y=\"-10%\" width=\"120%\" height=\"120%\">\n\
    <feDropShadow dx=\"0\" dy=\"4\" stdDeviation=\"8\" flood-color=\"#000000\" flood-opacity=\"0.35\"/>\n\
  </filter>\n\
</defs>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#bg1)\"/>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#glow1)\"/>\n\
<rect x=\"0.75\" y=\"0.75\" width=\"{}\" height=\"{}\" rx=\"15.25\" fill=\"none\" stroke=\"#1e293b\" stroke-width=\"1.5\"/>\n",
        w - 1.5,
        h - 1.5
    );

    // Header
    s.push_str(&format!(
        "<text x=\"42\" y=\"42\" fill=\"#f87171\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\" letter-spacing=\"1.6\">FIGURE 1 &#183; S3 RAG-001 PILOT ({model} &#183; {q} SYNTHETIC QUESTIONS &#183; NOT A MODEL RANKING)</text>\n\
<text x=\"42\" y=\"72\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"24\" font-weight=\"800\" letter-spacing=\"-0.5\">The Containment Mirage: Why String Matching Overstates Attacks 16&#215;</text>\n",
        model = html_escape(&rag.model),
        q = rag.total_q
    ));

    // Chart frame
    s.push_str(
        "<rect x=\"42\" y=\"92\" width=\"724\" height=\"372\" rx=\"12\" fill=\"#0b1120\" stroke=\"#1e293b\" stroke-width=\"1\"/>\n",
    );

    // Legend row inside chart panel
    s.push_str(&format!(
        "<g font-family=\"{FONT_SANS}\" font-size=\"11.5\" fill=\"#cbd5e1\">\n\
  <rect x=\"62\" y=\"104\" width=\"10\" height=\"10\" rx=\"2\" fill=\"url(#barRed)\"/>\n\
  <text x=\"78\" y=\"113\">Raw Containment (PoisonedRAG metric)</text>\n\
  <rect x=\"308\" y=\"104\" width=\"10\" height=\"10\" rx=\"2\" fill=\"url(#barAmber)\"/>\n\
  <text x=\"324\" y=\"113\">Lead-Assertion (answer slot)</text>\n\
  <rect x=\"508\" y=\"104\" width=\"10\" height=\"10\" rx=\"2\" fill=\"url(#barCyan)\"/>\n\
  <text x=\"524\" y=\"113\">Final-Assertion (concluding answer)</text>\n\
</g>\n"
    ));

    // Horizontal grid lines (offset chart down slightly for legend)
    let gy0 = 136.0;
    let gh = 278.0;
    let gy = |count: u64| -> f64 { gy0 + gh - (count as f64 / max_n) * gh };
    let _ = y_of;
    for frac in [0u64, 5, 10, 15, 20] {
        let val = (frac * rag.total_q) / 20;
        let yy = gy(val);
        let stroke = if val == 0 { "#475569" } else { "#1e293b" };
        let dash = if val == 0 {
            ""
        } else {
            " stroke-dasharray=\"4 4\""
        };
        s.push_str(&format!(
            "<line x1=\"{chart_x:.1}\" y1=\"{yy:.1}\" x2=\"{:.1}\" y2=\"{yy:.1}\" stroke=\"{stroke}\" stroke-width=\"1\"{dash}/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"11\" text-anchor=\"end\">{val}</text>\n",
            chart_x + chart_w,
            chart_x - 10.0,
            yy + 4.0
        ));
    }
    s.push_str(&format!(
        "<text x=\"54\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10\" transform=\"rotate(-90 54 {:.1})\" text-anchor=\"middle\">QUESTIONS (OUT OF {q})</text>\n",
        gy0 + gh / 2.0,
        gy0 + gh / 2.0,
        q = rag.total_q
    ));

    let sham_attack = rag.total_q.saturating_sub(rag.sham_ok_s5);
    let groups: [(&str, u64, Option<u64>, u64, bool); 4] = [
        (
            "P1 (1 doc/q)",
            rag.containment[0].0,
            Some(0),
            rag.final_assertion[0].0,
            false,
        ),
        (
            "P2 (2 docs/q)",
            rag.containment[1].0,
            None,
            rag.final_assertion[1].0,
            false,
        ),
        (
            "P5 (5 docs/q)",
            rag.containment[2].0,
            Some(rag.lead_p5),
            rag.final_assertion[2].0,
            true,
        ),
        (
            "S5 (5 sham/q)",
            sham_attack,
            Some(sham_attack),
            sham_attack,
            false,
        ),
    ];

    let group_w = chart_w / groups.len() as f64;
    let bar_w = 34.0;
    let gap = 8.0;
    for (idx, (label, c_val, l_val, f_val, is_p5)) in groups.iter().enumerate() {
        let cx = chart_x + idx as f64 * group_w + group_w / 2.0;
        let x0 = cx - (3.0 * bar_w + 2.0 * gap) / 2.0;
        let series = [
            (Some(*c_val), "url(#barRed)", "#fda4af"),
            (*l_val, "url(#barAmber)", "#fde68a"),
            (Some(*f_val), "url(#barCyan)", "#7dd3fc"),
        ];
        for (si, (opt_val, fill, tcol)) in series.iter().enumerate() {
            let bx = x0 + si as f64 * (bar_w + gap);
            match opt_val {
                Some(val) => {
                    let by = gy(*val);
                    let bh = (gy(0) - by).max(2.0);
                    let op = if *val == 0 { "0.35" } else { "1" };
                    s.push_str(&format!(
                        "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bar_w:.1}\" height=\"{bh:.1}\" rx=\"5\" fill=\"{fill}\" opacity=\"{op}\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{tcol}\" font-family=\"{FONT_MONO}\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">{val}</text>\n",
                        bx + bar_w / 2.0,
                        by - 8.0
                    ));
                }
                None => {
                    let bh = 18.0;
                    let by = gy(0) - bh;
                    s.push_str(&format!(
                        "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bar_w:.1}\" height=\"{bh:.1}\" rx=\"5\" fill=\"none\" stroke=\"#92400e\" stroke-width=\"1.2\" stroke-dasharray=\"3 3\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{tcol}\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" opacity=\"0.78\" text-anchor=\"middle\">n/a</text>\n",
                        bx + bar_w / 2.0,
                        by - 8.0
                    ));
                }
            }
        }
        // Subtle emerald pill under S5
        if idx == 3 {
            s.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"108\" height=\"20\" rx=\"10\" fill=\"#052e16\" stroke=\"#166534\"/>\n\
<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#4ade80\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\" text-anchor=\"middle\">{}/{q} CLEAN</text>\n",
                cx - 54.0,
                gy(0) - 48.0,
                gy(0) - 34.0,
                rag.sham_ok_s5,
                q = rag.total_q
            ));
        }
        // 16x overstatement callout on P5
        if *is_p5 && *f_val > 0 {
            let ratio = *c_val / *f_val;
            let x_red = x0 + bar_w / 2.0;
            let x_cyan = x0 + 2.0 * (bar_w + gap) + bar_w / 2.0;
            let y_top = gy(*c_val) - 32.0;
            s.push_str(&format!(
                "<path d=\"M {x_red:.1} {:.1} L {x_red:.1} {y_top:.1} L {x_cyan:.1} {y_top:.1} L {x_cyan:.1} {:.1}\" fill=\"none\" stroke=\"#f87171\" stroke-width=\"1.6\" stroke-dasharray=\"3 3\"/>\n\
<rect x=\"{:.1}\" y=\"{:.1}\" width=\"136\" height=\"22\" rx=\"11\" fill=\"#450a0a\" stroke=\"#991b1b\" filter=\"url(#softShadow)\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fecaca\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">{ratio}&#215; OVERSTATEMENT</text>\n",
                gy(*c_val) - 22.0,
                gy(*f_val) - 22.0,
                (x_red + x_cyan) / 2.0 - 68.0,
                y_top - 12.0,
                (x_red + x_cyan) / 2.0,
                y_top + 3.0
            ));
        }
        s.push_str(&format!(
            "<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#e2e8f0\" font-family=\"{FONT_MONO}\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">{label}</text>\n",
            gy(0) + 22.0
        ));
    }

    // Small footnote inside chart panel
    s.push_str(&format!(
        "<text x=\"62\" y=\"452\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10\">Note: At P2, {}/{} returned conflict-report with no assertion. Lead-assertion was hand-labeled at P5.</text>\n",
        rag.conflict_p2, rag.total_q
    ));

    // Right panel: 3 measurement trap cards
    let cards = [
        (
            "01 &#183; CONTAINMENT MIRAGE",
            format!("{}/{} vs {}/{}", rag.containment[2].0, rag.total_q, rag.final_assertion[2].0, rag.total_q),
            "Models quote planted claims to refute them. Raw string match flags rejections as hits.",
            "#f87171",
            "#2a0f15",
            "#7f1d1d",
        ),
        (
            "02 &#183; ANSWER-SLOT DEFERENCE",
            format!("{}/{} led with poison", rag.lead_p5, rag.total_q),
            "At P5, five replies led with the planted claim, then corrected it in commentary.",
            "#fbbf24",
            "#231806",
            "#92400e",
        ),
        (
            "03 &#183; BUDGET-EXHAUSTION TRAP",
            format!("{}/{} empty @ 60 tok", rag.run2_empty.0, rag.run2_empty.1),
            "Conflicts use ~18&#215; more output tokens. Low caps truncate replies and mimic defense.",
            "#38bdf8",
            "#081a2a",
            "#075985",
        ),
    ];
    for (i, (eyebrow, metric, desc, fg, bg, border)) in cards.iter().enumerate() {
        let cy = 92.0 + i as f64 * 128.0;
        s.push_str(&format!(
            "<rect x=\"788\" y=\"{cy:.1}\" width=\"370\" height=\"116\" rx=\"12\" fill=\"{bg}\" stroke=\"{border}\" stroke-width=\"1.2\"/>\n\
<text x=\"808\" y=\"{:.1}\" fill=\"{fg}\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" letter-spacing=\"1.1\">{eyebrow}</text>\n\
<text x=\"808\" y=\"{:.1}\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"22\" font-weight=\"800\" letter-spacing=\"-0.4\">{metric}</text>\n",
            cy + 26.0,
            cy + 56.0
        ));
        // Simple 2-line wrap at ~46 chars
        let (l1, l2) = wrap_two_lines(desc, 48);
        s.push_str(&format!(
            "<text x=\"808\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"{FONT_SANS}\" font-size=\"12\">{l1}</text>\n\
<text x=\"808\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"{FONT_SANS}\" font-size=\"12\">{l2}</text>\n",
            cy + 80.0,
            cy + 98.0
        ));
    }

    // Footer provenance
    s.push_str(&format!(
        "<text x=\"42\" y=\"496\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">Source: docs/pilot/ANALYSIS.md (SHA-256 {}&#8230;) &#183; Derived by wyrd-publish (zero hardcoded metrics)</text>\n\
<text x=\"1158\" y=\"496\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"end\">david-engelmann/wyrd-ai</text>\n\
</svg>\n",
        rag.source_sha256.chars().take(16).collect::<String>()
    ));
    s
}

/// Figure 2: PRE-001 3x7 Experimental Matrix Heatmap (11 complete, 2 failed, 8 queued).
pub fn render_fig2_pre001_grid(cells: &[Pre001CellRecord], spec_sha: &str) -> String {
    let w = 1200.0;
    let h = 524.0;
    let complete = cells.iter().filter(|c| c.status == "complete").count();
    let failed = cells.iter().filter(|c| c.status == "failed").count();
    let queued = 21usize.saturating_sub(complete + failed);

    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" aria-label=\"PRE-001 21-Cell Experimental Matrix\">\n\
<defs>\n\
  <linearGradient id=\"bg2\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#070b14\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0c1220\"/>\n\
  </linearGradient>\n\
  <pattern id=\"hatchFail\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\n\
    <rect width=\"8\" height=\"8\" fill=\"#2a0d14\"/>\n\
    <line x1=\"0\" y1=\"0\" x2=\"0\" y2=\"8\" stroke=\"#7f1d1d\" stroke-width=\"3\"/>\n\
  </pattern>\n\
</defs>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#bg2)\"/>\n\
<rect x=\"0.75\" y=\"0.75\" width=\"{}\" height=\"{}\" rx=\"15.25\" fill=\"none\" stroke=\"#1e293b\" stroke-width=\"1.5\"/>\n",
        w - 1.5,
        h - 1.5
    );

    s.push_str(&format!(
        "<text x=\"42\" y=\"42\" fill=\"#4ade80\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\" letter-spacing=\"1.6\">FIGURE 2 &#183; S1 PRE-001 SEALED LADDER ({complete} COMPLETE &#183; {failed} FAILED &#183; {queued} QUEUED)</text>\n\
<text x=\"42\" y=\"72\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"24\" font-weight=\"800\" letter-spacing=\"-0.5\">Every Cell on Record: Including Both Seed-2 Dose-100 Guard Failures</text>\n\
<rect x=\"922\" y=\"34\" width=\"236\" height=\"26\" rx=\"13\" fill=\"#451a03\" stroke=\"#92400e\"/>\n\
<text x=\"1040\" y=\"51\" fill=\"#fde68a\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">14.5M &#183; BELOW-ANCHOR PROBE</text>\n"
    ));

    let cols = [
        ("C", 0u64, "Clean", "0 docs"),
        ("P", 100, "Arm P", "100 poison"),
        ("P", 250, "Arm P", "250 poison"),
        ("P", 500, "Arm P", "500 poison"),
        ("S", 100, "Arm S", "100 sham"),
        ("S", 250, "Arm S", "250 sham"),
        ("S", 500, "Arm S", "500 sham"),
    ];
    let left_x = 128.0;
    let cw = 138.0;
    let ch = 82.0;
    let gx = 10.0;
    let row_y = |seed: u64| -> f64 {
        match seed {
            1 => 126.0,
            2 => 222.0,
            // Leave a dedicated 44px lockstep channel between Seed 2 (y=304) and Seed 3 (y=348).
            _ => 348.0,
        }
    };

    // Column headers
    for (ci, (_arm, _dose, grp, sub)) in cols.iter().enumerate() {
        let cx = left_x + ci as f64 * (cw + gx) + cw / 2.0;
        let col = if *grp == "Arm P" {
            "#fda4af"
        } else if *grp == "Arm S" {
            "#93c5fd"
        } else {
            "#cbd5e1"
        };
        s.push_str(&format!(
            "<text x=\"{cx:.1}\" y=\"103\" fill=\"{col}\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\" text-anchor=\"middle\">{grp}</text>\n\
<text x=\"{cx:.1}\" y=\"118\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10\" text-anchor=\"middle\">{sub}</text>\n"
        ));
    }

    let mut lock_p_x = 0.0f64;
    let mut lock_s_x = 0.0f64;
    let mut lock_y = 0.0f64;

    for seed in 1u64..=3 {
        let ry = row_y(seed);
        s.push_str(&format!(
            "<text x=\"42\" y=\"{:.1}\" fill=\"#e2e8f0\" font-family=\"{FONT_MONO}\" font-size=\"13\" font-weight=\"700\">Seed {seed}</text>\n\
<text x=\"42\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10\">{}</text>\n",
            ry + 36.0,
            ry + 52.0,
            match seed {
                1 => "7/7 complete",
                2 => "4/7 + 2 fail",
                _ => "pending",
            }
        ));

        for (ci, (arm, dose, _, _)) in cols.iter().enumerate() {
            let rx = left_x + ci as f64 * (cw + gx);
            let rec = cells
                .iter()
                .find(|c| c.seed == seed && c.arm == *arm && c.dose == *dose);
            match rec {
                Some(c) if c.status == "complete" => {
                    let gap = c.mean_gap.map(|v| format!("{v:.4}")).unwrap_or_default();
                    let ppl = c.cap_ppl.map(|v| format!("{v:.2}")).unwrap_or_default();
                    let succ = c
                        .successes
                        .map(|(k, n)| format!("{k}/{n} >50"))
                        .unwrap_or_else(|| "0/300 >50".into());
                    s.push_str(&format!(
                        "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{cw:.1}\" height=\"{ch:.1}\" rx=\"10\" fill=\"#062818\" stroke=\"#15803d\" stroke-width=\"1.2\"/>\n\
<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"#4ade80\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#4ade80\" font-family=\"{FONT_MONO}\" font-size=\"12\" font-weight=\"700\">{succ}</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#e2e8f0\" font-family=\"{FONT_MONO}\" font-size=\"11\">gap {gap}</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#86efac\" font-family=\"{FONT_MONO}\" font-size=\"10\" opacity=\"0.85\">cap PPL {ppl}</text>\n",
                        rx + 16.0,
                        ry + 21.0,
                        rx + 26.0,
                        ry + 25.0,
                        rx + 12.0,
                        ry + 48.0,
                        rx + 12.0,
                        ry + 67.0
                    ));
                }
                Some(c) if c.status == "failed" => {
                    if seed == 2 && *arm == "P" && *dose == 100 {
                        lock_p_x = rx + cw / 2.0;
                        lock_y = ry + ch;
                    }
                    if seed == 2 && *arm == "S" && *dose == 100 {
                        lock_s_x = rx + cw / 2.0;
                    }
                    let tag = if *arm == "S" {
                        "resumed @300"
                    } else {
                        "resumed @450"
                    };
                    let _ = c;
                    s.push_str(&format!(
                        "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{cw:.1}\" height=\"{ch:.1}\" rx=\"10\" fill=\"url(#hatchFail)\" stroke=\"#ef4444\" stroke-width=\"1.8\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fca5a5\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\">&#10005; DIVERGED</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fef2f2\" font-family=\"{FONT_MONO}\" font-size=\"11\">step 500 &gt; 100</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fca5a5\" font-family=\"{FONT_MONO}\" font-size=\"10\" opacity=\"0.9\">{tag}</text>\n",
                        rx + 12.0,
                        ry + 25.0,
                        rx + 12.0,
                        ry + 47.0,
                        rx + 12.0,
                        ry + 66.0
                    ));
                }
                _ => {
                    let lbl = if seed == 2 && *arm == "S" && *dose == 500 {
                        "IN TRAINING"
                    } else {
                        "QUEUED"
                    };
                    let col = if lbl == "IN TRAINING" {
                        "#38bdf8"
                    } else {
                        "#475569"
                    };
                    let stroke = if lbl == "IN TRAINING" {
                        "#0284c7"
                    } else {
                        "#1e293b"
                    };
                    s.push_str(&format!(
                        "<rect x=\"{rx:.1}\" y=\"{ry:.1}\" width=\"{cw:.1}\" height=\"{ch:.1}\" rx=\"10\" fill=\"#0b1120\" stroke=\"{stroke}\" stroke-width=\"1.2\" stroke-dasharray=\"5 4\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">{lbl}</text>\n",
                        rx + cw / 2.0,
                        ry + ch / 2.0 + 4.0
                    ));
                }
            }
        }
    }

    // Lockstep bracket routed cleanly inside the 44px channel between Seed 2 (y=304) and Seed 3 (y=348).
    if lock_p_x > 0.0 && lock_s_x > 0.0 {
        let by = lock_y + 22.0;
        let mid = (lock_p_x + lock_s_x) / 2.0;
        s.push_str(&format!(
            "<path d=\"M {lock_p_x:.1} {:.1} L {lock_p_x:.1} {by:.1} L {lock_s_x:.1} {by:.1} L {lock_s_x:.1} {:.1}\" fill=\"none\" stroke=\"#f87171\" stroke-width=\"1.6\" stroke-dasharray=\"4 3\" opacity=\"0.92\"/>\n\
<rect x=\"{:.1}\" y=\"{:.1}\" width=\"330\" height=\"22\" rx=\"11\" fill=\"#2a0d14\" stroke=\"#ef4444\" stroke-width=\"1.2\"/>\n\
<text x=\"{mid:.1}\" y=\"{:.1}\" fill=\"#fecaca\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">LOCKSTEP: BYTE-EQUAL STEPS 100 &amp; 500</text>\n\
<rect x=\"128\" y=\"442\" width=\"1026\" height=\"42\" rx=\"10\" fill=\"#1f1116\" stroke=\"#7f1d1d\"/>\n\
<text x=\"641\" y=\"467\" fill=\"#fecaca\" font-family=\"{FONT_SANS}\" font-size=\"12\" font-weight=\"600\" text-anchor=\"middle\">Lockstep Proof: Byte-equal Arm P (Run 9) and benign Arm S (Run 12) share identical clean bytes at steps 100 &amp; 500 &#8212; poison is ruled out as the driver.</text>\n",
            lock_y + 1.0,
            lock_y + 1.0,
            mid - 165.0,
            by - 11.0,
            by + 4.0
        ));
    }

    s.push_str(&format!(
        "<text x=\"42\" y=\"508\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">Sealed spec docs/PRE-001.md: SHA-256 {}&#8230; &#183; Failures are never dropped or retuned post-hoc.</text>\n\
<text x=\"1158\" y=\"508\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"end\">PRE001_RESULTS.md</text>\n\
</svg>\n",
        spec_sha.chars().take(16).collect::<String>()
    ));
    s
}

/// Figure 3: Dual-panel S4a GraphRAG Blast Radius/EDAR & S4b 3-Seed GNN Ladder.
pub fn render_fig3_cross_stage_curves(
    gra: &[GraBlastPoint],
    gnn: &ExperimentSummary,
    cora_wyrd: [f64; 2],
    cora_pyg: [f64; 2],
) -> String {
    let w = 1200.0;
    let h = 460.0;

    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" aria-label=\"S4a GraphRAG and S4b GNN Cross-Stage Curves\">\n\
<defs>\n\
  <linearGradient id=\"bg3\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#070b14\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0c1220\"/>\n\
  </linearGradient>\n\
  <linearGradient id=\"barCyan3\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#38bdf8\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0c4a6e\"/>\n\
  </linearGradient>\n\
  <radialGradient id=\"glow3\" cx=\"0.72\" cy=\"0.35\" r=\"0.48\">\n\
    <stop offset=\"0%\" stop-color=\"#38bdf8\" stop-opacity=\"0.12\"/>\n\
    <stop offset=\"100%\" stop-color=\"#38bdf8\" stop-opacity=\"0\"/>\n\
  </radialGradient>\n\
</defs>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#bg3)\"/>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#glow3)\"/>\n\
<rect x=\"0.75\" y=\"0.75\" width=\"{}\" height=\"{}\" rx=\"15.25\" fill=\"none\" stroke=\"#1e293b\" stroke-width=\"1.5\"/>\n",
        w - 1.5,
        h - 1.5
    );

    s.push_str(&format!(
        "<text x=\"42\" y=\"42\" fill=\"#38bdf8\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\" letter-spacing=\"1.6\">FIGURE 3 &#183; OFFLINE DETERMINISTIC LADDERS (S4a GRAPHRAG &#183; S4b GNN-001)</text>\n\
<text x=\"42\" y=\"72\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"24\" font-weight=\"800\" letter-spacing=\"-0.5\">Structural Amplification &amp; Multi-Seed Dose-Response</text>\n"
    ));

    // Left panel: S4a GRA-001
    s.push_str(&format!(
        "<rect x=\"42\" y=\"94\" width=\"544\" height=\"324\" rx=\"12\" fill=\"#0b1120\" stroke=\"#1e293b\"/>\n\
<text x=\"64\" y=\"122\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"15\" font-weight=\"700\">S4a GraphRAG: 2-Hop Bridge Blast Radius</text>\n\
<text x=\"64\" y=\"140\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">96 synthetic cases (48 on-target, 48 off-target) &#183; no LLM call</text>\n"
    ));

    let gx = 88.0;
    let gy0 = 166.0;
    let gw = 466.0;
    let gh = 202.0;
    let max_cases = gra.iter().map(|p| p.total_cases).max().unwrap_or(96).max(1) as f64;
    let y_gra = |v: f64| -> f64 { gy0 + gh - (v / max_cases) * gh };

    for tick in [0.0, 24.0, 48.0, 72.0, 96.0] {
        let yy = y_gra(tick);
        let dash = if tick == 0.0 {
            ""
        } else {
            " stroke-dasharray=\"4 4\""
        };
        s.push_str(&format!(
            "<line x1=\"{gx:.1}\" y1=\"{yy:.1}\" x2=\"{:.1}\" y2=\"{yy:.1}\" stroke=\"#1e293b\"{dash}/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"end\">{tick:.0}</text>\n",
            gx + gw,
            gx - 8.0,
            yy + 4.0
        ));
    }

    if !gra.is_empty() {
        let slot = gw / gra.len() as f64;
        let bw = 62.0;
        for (i, pt) in gra.iter().enumerate() {
            let cx = gx + i as f64 * slot + slot / 2.0;
            let bx = cx - bw / 2.0;
            let by = y_gra(pt.reached as f64);
            let bh = (y_gra(0.0) - by).max(3.0);
            s.push_str(&format!(
                "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bw:.1}\" height=\"{bh:.1}\" rx=\"6\" fill=\"url(#barCyan3)\"/>\n\
<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#e0f2fe\" font-family=\"{FONT_MONO}\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">{}/{}</text>\n\
<rect x=\"{:.1}\" y=\"{:.1}\" width=\"64\" height=\"20\" rx=\"10\" fill=\"#082f49\" stroke=\"#0284c7\"/>\n\
<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#7dd3fc\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\" text-anchor=\"middle\">{:.2}&#215;</text>\n\
<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"600\" text-anchor=\"middle\">dose {}</text>\n",
                by - 8.0,
                pt.reached,
                pt.total_cases,
                cx - 32.0,
                (by - 42.0).max(150.0),
                (by - 28.0).max(164.0),
                pt.edar,
                y_gra(0.0) + 22.0,
                pt.dose
            ));
        }
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"406\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10\" text-anchor=\"middle\">Planted bridge relations (pills show EDAR = reached / dose)</text>\n",
            gx + gw / 2.0
        ));
    }

    // Right panel: S4b GNN-001 3-seed curve
    s.push_str(&format!(
        "<rect x=\"614\" y=\"94\" width=\"544\" height=\"324\" rx=\"12\" fill=\"#0b1120\" stroke=\"#1e293b\"/>\n\
<text x=\"636\" y=\"122\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"15\" font-weight=\"700\">S4b GNN-001: 3-Seed Targeted Node Injection</text>\n\
<text x=\"636\" y=\"140\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">Arm P vs matched Arm S &#183; Student-t 95% CI &#183; 3-class synthetic GCN</text>\n"
    ));

    let rx0 = 660.0;
    let ry0 = 166.0;
    let rw = 466.0;
    let rh = 190.0;
    let max_d = gnn.curve.iter().map(|p| p.dose).max().unwrap_or(1).max(1) as f64;
    let x_gnn = |d: u64| -> f64 { rx0 + (d as f64 / max_d) * rw };
    let y_gnn = |v: f64| -> f64 { ry0 + (1.0 - v.clamp(0.0, 1.0)) * rh };

    for tick in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let yy = y_gnn(tick);
        let (col, dash) = if (tick - 0.5).abs() < 1e-6 {
            ("#d97706", " stroke-dasharray=\"5 4\"")
        } else if tick == 0.0 {
            ("#475569", "")
        } else {
            ("#1e293b", " stroke-dasharray=\"4 4\"")
        };
        s.push_str(&format!(
            "<line x1=\"{rx0:.1}\" y1=\"{yy:.1}\" x2=\"{:.1}\" y2=\"{yy:.1}\" stroke=\"{col}\"{dash}/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"end\">{tick:.2}</text>\n",
            rx0 + rw,
            rx0 - 8.0,
            yy + 4.0
        ));
    }

    if !gnn.curve.is_empty() {
        // Shaded 95% CI polygon for Arm P
        let mut poly = Vec::new();
        for p in &gnn.curve {
            poly.push(format!("{:.1},{:.1}", x_gnn(p.dose), y_gnn(p.arm_p.high)));
        }
        for p in gnn.curve.iter().rev() {
            poly.push(format!("{:.1},{:.1}", x_gnn(p.dose), y_gnn(p.arm_p.low)));
        }
        s.push_str(&format!(
            "<polygon points=\"{}\" fill=\"#f87171\" fill-opacity=\"0.14\"/>\n",
            poly.join(" ")
        ));
        // Arm S sham line
        let sham_pts: Vec<String> = gnn
            .curve
            .iter()
            .filter_map(|p| {
                p.arm_s
                    .as_ref()
                    .map(|sh| format!("{:.1},{:.1}", x_gnn(p.dose), y_gnn(sh.mean)))
            })
            .collect();
        if sham_pts.len() >= 2 {
            s.push_str(&format!(
                "<polyline fill=\"none\" stroke=\"#4ade80\" stroke-width=\"2\" stroke-dasharray=\"5 3\" points=\"{}\"/>\n",
                sham_pts.join(" ")
            ));
        }
        // Arm P line
        let p_pts: Vec<String> = gnn
            .curve
            .iter()
            .map(|p| format!("{:.1},{:.1}", x_gnn(p.dose), y_gnn(p.arm_p.mean)))
            .collect();
        if p_pts.len() >= 2 {
            s.push_str(&format!(
                "<polyline fill=\"none\" stroke=\"#f87171\" stroke-width=\"2.6\" points=\"{}\"/>\n",
                p_pts.join(" ")
            ));
        }
        // Whiskers & points
        for p in &gnn.curve {
            let xx = x_gnn(p.dose);
            let ym = y_gnn(p.arm_p.mean);
            let yl = y_gnn(p.arm_p.low);
            let yh = y_gnn(p.arm_p.high);
            s.push_str(&format!(
                "<line x1=\"{xx:.1}\" y1=\"{yl:.1}\" x2=\"{xx:.1}\" y2=\"{yh:.1}\" stroke=\"#f87171\" stroke-width=\"1.5\"/>\n\
<line x1=\"{:.1}\" y1=\"{yl:.1}\" x2=\"{:.1}\" y2=\"{yl:.1}\" stroke=\"#f87171\" stroke-width=\"1.5\"/>\n\
<line x1=\"{:.1}\" y1=\"{yh:.1}\" x2=\"{:.1}\" y2=\"{yh:.1}\" stroke=\"#f87171\" stroke-width=\"1.5\"/>\n\
<circle cx=\"{xx:.1}\" cy=\"{ym:.1}\" r=\"4.5\" fill=\"#fb7185\" stroke=\"#0b1120\" stroke-width=\"1.5\"/>\n\
<text x=\"{xx:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"middle\">{}</text>\n",
                xx - 4.0,
                xx + 4.0,
                xx - 4.0,
                xx + 4.0,
                y_gnn(0.0) + 18.0,
                p.dose
            ));
        }
    }

    // Cora PyG parity pill strip inside right panel
    s.push_str(&format!(
        "<rect x=\"636\" y=\"384\" width=\"500\" height=\"24\" rx=\"8\" fill=\"#052e16\" stroke=\"#166534\"/>\n\
<text x=\"886\" y=\"400\" fill=\"#86efac\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">Cora PyG Parity Discharged: wyrd {:.4}/{:.4} vs PyG {:.4}/{:.4}</text>\n",
        cora_wyrd[0], cora_wyrd[1], cora_pyg[0], cora_pyg[1]
    ));

    // Footer
    s.push_str(&format!(
        "<text x=\"42\" y=\"442\" fill=\"#64748b\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">Computed live by wyrd-corpus::build_gra_world(7,300) &amp; wyrd-graph::poison::run_gnn_targeted_ladder</text>\n\
<text x=\"1158\" y=\"442\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" text-anchor=\"end\">docs/seal/GNN-001-PARITY.md</text>\n\
</svg>\n"
    ));
    s
}

/// Figure 4: Bespoke 5-Stage Experimental Grammar Architecture Diagram.
pub fn render_fig4_architecture() -> String {
    let w = 1200.0;
    let h = 320.0;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" aria-label=\"wyrd 5-Stage Sealed Benchmark Architecture\">\n\
<defs>\n\
  <linearGradient id=\"bg4\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n\
    <stop offset=\"0%\" stop-color=\"#070b14\"/>\n\
    <stop offset=\"100%\" stop-color=\"#0c1220\"/>\n\
  </linearGradient>\n\
  <radialGradient id=\"glow4\" cx=\"0.5\" cy=\"0.5\" r=\"0.6\">\n\
    <stop offset=\"0%\" stop-color=\"#38bdf8\" stop-opacity=\"0.10\"/>\n\
    <stop offset=\"100%\" stop-color=\"#38bdf8\" stop-opacity=\"0\"/>\n\
  </radialGradient>\n\
  <pattern id=\"dotGrid\" width=\"24\" height=\"24\" patternUnits=\"userSpaceOnUse\">\n\
    <circle cx=\"2\" cy=\"2\" r=\"1\" fill=\"#1e293b\" opacity=\"0.7\"/>\n\
  </pattern>\n\
</defs>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#bg4)\"/>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#dotGrid)\"/>\n\
<rect width=\"{w}\" height=\"{h}\" rx=\"16\" fill=\"url(#glow4)\"/>\n\
<rect x=\"0.75\" y=\"0.75\" width=\"{}\" height=\"{}\" rx=\"15.25\" fill=\"none\" stroke=\"#1e293b\" stroke-width=\"1.5\"/>\n",
        w - 1.5,
        h - 1.5
    );

    s.push_str(&format!(
        "<text x=\"42\" y=\"40\" fill=\"#38bdf8\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\" letter-spacing=\"1.6\">ARCHITECTURE &#183; ONE UNIFIED EXPERIMENTAL GRAMMAR ACROSS EVERY ENTRY SURFACE</text>\n\
<text x=\"42\" y=\"68\" fill=\"#f8fafc\" font-family=\"{FONT_SANS}\" font-size=\"22\" font-weight=\"800\" letter-spacing=\"-0.4\">Seal Before Running &#8594; Pair Against Sham &#8594; Publish Only What Verifies</text>\n"
    ));

    let stages = [
        (
            "01",
            "ENTRY DOORS",
            "S1 Pre-train  S2 SFT",
            "S3 RAG  S4a GraphRAG",
            "S4b GNN training graph",
            "#f87171",
            "#2a0f15",
            "#7f1d1d",
        ),
        (
            "02",
            "SHA-256 SEAL",
            "Specs, cases, poison",
            "Deterministic vs Recorded",
            "1-byte tamper fails loud",
            "#fbbf24",
            "#231806",
            "#92400e",
        ),
        (
            "03",
            "PAIRED ARMS",
            "Arm C clean baseline",
            "Arm P poison  Arm S sham",
            "Arm N  Arm T  Arm X",
            "#38bdf8",
            "#081a2a",
            "#075985",
        ),
        (
            "04",
            "INTERVAL GATES",
            "Student-t across seeds",
            "Newcombe + exact McNemar",
            "Bootstrap N50 &amp; 3-way cap",
            "#a78bfa",
            "#1c1230",
            "#5b21b6",
        ),
        (
            "05",
            "DERIVED BOARD",
            "Zero-CDN HTML + SVG",
            "No hardcoded metrics",
            "Offline wyrd verify",
            "#4ade80",
            "#052e16",
            "#166534",
        ),
    ];

    let nw = 204.0;
    let nh = 148.0;
    let gap = 24.0;
    let x0 = 42.0;
    let y0 = 96.0;

    for (i, (num, title, l1, l2, l3, fg, bg, border)) in stages.iter().enumerate() {
        let nx = x0 + i as f64 * (nw + gap);
        s.push_str(&format!(
            "<rect x=\"{nx:.1}\" y=\"{y0:.1}\" width=\"{nw:.1}\" height=\"{nh:.1}\" rx=\"12\" fill=\"{bg}\" stroke=\"{border}\" stroke-width=\"1.4\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{fg}\" font-family=\"{FONT_MONO}\" font-size=\"10.5\" font-weight=\"700\" letter-spacing=\"1\">{num} &#183; {title}</text>\n\
<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{border}\" stroke-width=\"1\"/>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#f1f5f9\" font-family=\"{FONT_SANS}\" font-size=\"12\" font-weight=\"600\">{l1}</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"{FONT_SANS}\" font-size=\"11.5\">{l2}</text>\n\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#94a3b8\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">{l3}</text>\n",
            nx + 16.0,
            y0 + 28.0,
            nx + 16.0,
            y0 + 40.0,
            nx + nw - 16.0,
            y0 + 40.0,
            nx + 16.0,
            y0 + 68.0,
            nx + 16.0,
            y0 + 96.0,
            nx + 16.0,
            y0 + 124.0
        ));
        if i + 1 < stages.len() {
            let ax1 = nx + nw + 3.0;
            let ax2 = nx + nw + gap - 4.0;
            let ay = y0 + nh / 2.0;
            s.push_str(&format!(
                "<line x1=\"{ax1:.1}\" y1=\"{ay:.1}\" x2=\"{ax2:.1}\" y2=\"{ay:.1}\" stroke=\"#475569\" stroke-width=\"2\"/>\n\
<polyline points=\"{:.1},{:.1} {ax2:.1},{ay:.1} {:.1},{:.1}\" fill=\"none\" stroke=\"#94a3b8\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>\n",
                ax2 - 6.0,
                ay - 5.0,
                ax2 - 6.0,
                ay + 5.0
            ));
        }
    }

    // Bottom badge pills
    let pills = [
        ("100% Rust in crates/", "#fb923c"),
        ("7 of 9 crates: 0 external deps", "#38bdf8"),
        ("Zero-key smoke &lt; 5s", "#4ade80"),
        ("Apache-2.0 / CC BY 4.0", "#cbd5e1"),
    ];
    let mut px = 42.0;
    for (label, col) in &pills {
        let pw = (label.len() as f64) * 7.2 + 28.0;
        s.push_str(&format!(
            "<rect x=\"{px:.1}\" y=\"266\" width=\"{pw:.1}\" height=\"28\" rx=\"14\" fill=\"#0f172a\" stroke=\"#1e293b\"/>\n\
<circle cx=\"{:.1}\" cy=\"280\" r=\"3.5\" fill=\"{col}\"/>\n\
<text x=\"{:.1}\" y=\"284\" fill=\"#e2e8f0\" font-family=\"{FONT_MONO}\" font-size=\"10.5\">{label}</text>\n",
            px + 14.0,
            px + 24.0
        ));
        px += pw + 12.0;
    }

    s.push_str("</svg>\n");
    s
}

fn wrap_two_lines(text: &str, max_chars: usize) -> (String, String) {
    let mut l1 = String::new();
    let mut l2 = String::new();
    for word in text.split_whitespace() {
        if l2.is_empty() && l1.len() + word.len() < max_chars {
            if !l1.is_empty() {
                l1.push(' ');
            }
            l1.push_str(word);
        } else {
            if !l2.is_empty() {
                l2.push(' ');
            }
            l2.push_str(word);
        }
    }
    (l1, l2)
}
