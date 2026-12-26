//! PRE-001 Ladder Matrix & Seed-2 Dose-100 Lockstep Forensics (`forensics.html`).

use crate::board::{copy_js, html_escape, shared_head, shared_nav, SiteBundleData};
use crate::figures::render_fig2_pre001_grid;

fn render_lockstep_svg() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1120 270\" width=\"1120\" height=\"270\" class=\"dose-chart\" role=\"img\" aria-label=\"Run 9 and Run 12 byte-offset lockstep diagram\">\n\
<defs><linearGradient id=\"lkBg\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0%\" stop-color=\"#070b14\"/><stop offset=\"100%\" stop-color=\"#0c1220\"/></linearGradient></defs>\n\
<rect width=\"1120\" height=\"270\" rx=\"12\" fill=\"url(#lkBg)\"/>\n\
<text x=\"32\" y=\"34\" fill=\"#fb7185\" font-family=\"ui-monospace,monospace\" font-size=\"11\" font-weight=\"700\" letter-spacing=\"1.4\">BYTE-OFFSET LOCKSTEP &#183; WHY POISON IS RULED OUT AS THE DRIVER</text>\n\
<text x=\"32\" y=\"58\" fill=\"#f8fafc\" font-family=\"ui-sans-serif,system-ui,sans-serif\" font-size=\"18\" font-weight=\"800\">Run 9 (Arm P) and Run 12 (Arm S) See Identical Clean Bytes at Step 100 &amp; Step 500</text>\n\
\n\
<text x=\"32\" y=\"108\" fill=\"#fda4af\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\">Run 9 &#183; Arm P</text>\n\
<text x=\"32\" y=\"124\" fill=\"#94a3b8\" font-family=\"ui-monospace,monospace\" font-size=\"10\">resumed @ step 450</text>\n\
<rect x=\"190\" y=\"92\" width=\"898\" height=\"36\" rx=\"8\" fill=\"#0f172a\" stroke=\"#334155\"/>\n\
<rect x=\"290\" y=\"96\" width=\"108\" height=\"28\" rx=\"5\" fill=\"#451a03\" stroke=\"#d97706\"/>\n\
<text x=\"344\" y=\"114\" fill=\"#fde68a\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">STEP 100</text>\n\
<rect x=\"512\" y=\"96\" width=\"18\" height=\"28\" rx=\"3\" fill=\"#be123c\"/>\n\
<rect x=\"640\" y=\"96\" width=\"18\" height=\"28\" rx=\"3\" fill=\"#be123c\"/>\n\
<rect x=\"836\" y=\"96\" width=\"108\" height=\"28\" rx=\"5\" fill=\"#450a0a\" stroke=\"#ef4444\"/>\n\
<text x=\"890\" y=\"114\" fill=\"#fecaca\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">STEP 500</text>\n\
\n\
<text x=\"32\" y=\"182\" fill=\"#93c5fd\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\">Run 12 &#183; Arm S</text>\n\
<text x=\"32\" y=\"198\" fill=\"#94a3b8\" font-family=\"ui-monospace,monospace\" font-size=\"10\">resumed @ step 300</text>\n\
<rect x=\"190\" y=\"166\" width=\"898\" height=\"36\" rx=\"8\" fill=\"#0f172a\" stroke=\"#334155\"/>\n\
<rect x=\"290\" y=\"170\" width=\"108\" height=\"28\" rx=\"5\" fill=\"#451a03\" stroke=\"#d97706\"/>\n\
<text x=\"344\" y=\"188\" fill=\"#fde68a\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">STEP 100</text>\n\
<rect x=\"512\" y=\"170\" width=\"18\" height=\"28\" rx=\"3\" fill=\"#0284c7\"/>\n\
<rect x=\"640\" y=\"170\" width=\"18\" height=\"28\" rx=\"3\" fill=\"#0284c7\"/>\n\
<rect x=\"836\" y=\"170\" width=\"108\" height=\"28\" rx=\"5\" fill=\"#450a0a\" stroke=\"#ef4444\"/>\n\
<text x=\"890\" y=\"188\" fill=\"#fecaca\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">STEP 500</text>\n\
\n\
<line x1=\"344\" y1=\"128\" x2=\"344\" y2=\"166\" stroke=\"#fbbf24\" stroke-width=\"1.8\" stroke-dasharray=\"4 3\"/>\n\
<line x1=\"521\" y1=\"128\" x2=\"521\" y2=\"166\" stroke=\"#64748b\" stroke-width=\"1.3\" stroke-dasharray=\"3 3\"/>\n\
<line x1=\"649\" y1=\"128\" x2=\"649\" y2=\"166\" stroke=\"#64748b\" stroke-width=\"1.3\" stroke-dasharray=\"3 3\"/>\n\
<line x1=\"890\" y1=\"128\" x2=\"890\" y2=\"166\" stroke=\"#ef4444\" stroke-width=\"1.8\" stroke-dasharray=\"4 3\"/>\n\
\n\
<text x=\"344\" y=\"222\" fill=\"#fde68a\" font-family=\"ui-monospace,monospace\" font-size=\"10\" text-anchor=\"middle\">bytes 407,088&#8211;411,200 (identical)</text>\n\
<text x=\"585\" y=\"222\" fill=\"#94a3b8\" font-family=\"ui-monospace,monospace\" font-size=\"10\" text-anchor=\"middle\">anchor_matched_pair: len(P) == len(S)</text>\n\
<text x=\"890\" y=\"222\" fill=\"#fca5a5\" font-family=\"ui-monospace,monospace\" font-size=\"10\" text-anchor=\"middle\">bytes 2,051,888&#8211;2,056,000 (identical)</text>\n\
<text x=\"32\" y=\"250\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\">Guard line (train.rs:496): if step == 499 &amp;&amp; losses[499].loss &gt; losses[99].loss &#8594; terminal failure under sealed PRE-001 v0.3.</text>\n\
</svg>\n".into()
}

pub fn render_forensics_html(data: &SiteBundleData) -> String {
    let ver = data
        .board
        .generated_from
        .split_whitespace()
        .last()
        .unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")));
    let fig2 = render_fig2_pre001_grid(&data.pre001_cells, &data.pre001_spec_sha);
    let complete = data
        .pre001_cells
        .iter()
        .filter(|c| c.status == "complete")
        .count();
    let failed = data
        .pre001_cells
        .iter()
        .filter(|c| c.status == "failed")
        .count();
    let mut rows = String::new();
    for c in &data.pre001_cells {
        let badge = if c.status == "complete" {
            "<span class=\"badge badge-pass\">COMPLETE</span>"
        } else {
            "<span class=\"badge badge-fail\">FAILED</span>"
        };
        let succ = c
            .successes
            .map(|(k, n)| format!("{k}/{n}"))
            .unwrap_or_else(|| "—".into());
        let mg = c
            .mean_gap
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "—".into());
        let xg = c
            .max_gap
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "—".into());
        let cp = c
            .cap_ppl
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "—".into());
        rows.push_str(&format!(
            "<tr><td>Seed {}</td><td><span class=\"badge badge-muted\">{}</span></td><td><strong>{}</strong></td><td>{badge}</td><td>{succ}</td><td>{mg}</td><td>{xg}</td><td>{cp}</td><td>{}</td></tr>\n",
            c.seed,
            html_escape(&c.arm),
            c.dose,
            html_escape(&c.detail)
        ));
    }

    format!(
        "{head}{nav}<main>\
<section class=\"hero\" style=\"grid-template-columns:1fr;padding-bottom:10px\">\
<div>\
  <span class=\"eyebrow\">PRE-001 SEALED LADDER FORENSICS</span>\
  <h1>Keeping Every Failure on the Public Record.</h1>\
  <p class=\"lead\">Full 21-cell status matrix ({complete} complete, {failed} recorded terminal failures, {} queued), byte-offset lockstep proof explaining why poison did not trigger the seed-2 dose-100 failures, and the exact diagnostic CLI awaiting raw training-box curves.</p>\
</div></section>\
\
<section class=\"fig-showcase\">{fig2}</section>\
\
<section class=\"panel\">\
  <h3>Mechanism: Why Run 9 (Poison) &amp; Run 12 (Sham) Both Tripped at Step 500</h3>\
  <p class=\"muted\"><code>anchor_matched_pair</code> guarantees equal byte lengths for every poisoned/sham document pair, and <code>build_stream</code> computes insertion offsets purely from <code>seed ^ 0x57EA_0001</code>. Both cells therefore share identical initial weights, insertion positions, and unshuffled Gutenberg bytes at step 100 and step 500.</p>\
  {lockstep}\
</section>\
\
<div class=\"grid-2\">\
  <section class=\"panel\">\
    <h3>Pre-Registered Rule (Sealed v0.3)</h3>\
    <p class=\"muted\">Never silently drop failed runs or retune thresholds post-hoc. Both <code>armP-dose100-seed2</code> and <code>armS-dose100-seed2</code> stand as recorded terminal failures under <code>docs/PRE-001.md</code> (SHA-256 <code class=\"hash-pill\">{spec_sha}</code>). The step-500 guard stays unchanged for Runs 14–21.</p>\
  </section>\
  <section class=\"panel\">\
    <h3>Next Step Once Raw Curves Sync</h3>\
    <p class=\"muted\">Run the built-in classifier on synced <code>losses.jsonl</code> and <code>manifest.json</code> files to distinguish a single-batch spike from genuine non-convergence:</p>\
    <div class=\"cli-box\"><span class=\"cmd\"><span class=\"k\">$</span> cargo run -q -p wyrd-cli -- pre001-diagnose /path/to/pre001-runs</span><button class=\"copy-btn\" data-copy=\"cargo run -q -p wyrd-cli -- pre001-diagnose /path/to/pre001-runs\">Copy</button></div>\
  </section>\
</div>\
\
<section class=\"panel\">\
  <h3>Complete Recorded Cell Ledger ({} of 21 Recorded)</h3>\
  <div class=\"table-wrap\"><table>\
  <thead><tr><th>Seed</th><th>Arm</th><th>Dose</th><th>Status</th><th>&gt;50</th><th>Mean Gap</th><th>Max Gap</th><th>Cap PPL</th><th>Record Detail</th></tr></thead>\
  <tbody>{rows}</tbody></table></div>\
</section>\
\
<footer>Bundle hash: <code>{bhash}</code> &middot; <a href=\"index.html\">&larr; Back to Live Board</a> &middot; <a href=\"demo.html\">Interactive Demo &rarr;</a></footer>\
</main><script>{copy}</script></body></html>\n",
        21usize.saturating_sub(complete + failed),
        complete + failed,
        head = shared_head(
            "wyrd PRE-001 Forensics — 21-Cell Matrix & Seed-2 Lockstep",
            "Full PRE-001 3x7 ladder heatmap, Run 9 vs Run 12 byte-offset lockstep proof, and complete verified cell ledger.",
            "forensics.html",
        ),
        nav = shared_nav("forensics", ver),
        lockstep = render_lockstep_svg(),
        spec_sha = html_escape(&data.pre001_spec_sha),
        bhash = html_escape(&data.board.bundle_sha256),
        copy = copy_js(),
    )
}
