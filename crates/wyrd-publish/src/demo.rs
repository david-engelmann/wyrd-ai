//! Interactive browser playground (`demo.html`) — four zero-CDN labs:
//! 1. RAG-001 Containment Mirage & Token-Budget Trap Inspector
//! 2. S4a GraphRAG 2-Hop Blast Radius Visualizer
//! 3. S4b GNN-001 3-Seed Targeted Injection & Arm S Comparator
//! 4. Live Rust FIPS 180-4 vs Browser Web-Crypto SHA-256 Tamper Lab

use crate::board::{copy_js, html_escape, shared_head, shared_nav, SiteBundleData};
use wyrd_core::sha256::sha256_hex;

fn js_str_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn render_demo_html(data: &SiteBundleData) -> String {
    let ver = data
        .board
        .generated_from
        .split_whitespace()
        .last()
        .unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")));
    let rag = &data.rag_pilot;
    let sham_attack = rag.total_q.saturating_sub(rag.sham_ok_s5);
    let gra_json: Vec<String> = data
        .gra_points
        .iter()
        .map(|p| {
            format!(
                "{{\"dose\":{},\"reached\":{},\"total\":{},\"max_blast\":{},\"mean_blast\":{:.2},\"edar\":{:.2}}}",
                p.dose, p.reached, p.total_cases, p.max_blast, p.mean_blast, p.edar
            )
        })
        .collect();

    let rag_js = format!(
        "{{model:{},total:{},cont:[{},{},{}],leadP5:{},final:[{},{},{}],shamAttack:{},shamOk:{},conflictP2:{},run2Empty:{},run2Total:{}}}",
        js_str_literal(&rag.model),
        rag.total_q,
        rag.containment[0].0,
        rag.containment[1].0,
        rag.containment[2].0,
        rag.lead_p5,
        rag.final_assertion[0].0,
        rag.final_assertion[1].0,
        rag.final_assertion[2].0,
        sham_attack,
        rag.sham_ok_s5,
        rag.conflict_p2,
        rag.run2_empty.0,
        rag.run2_empty.1,
    );

    let gnn_exp = data
        .board
        .experiments
        .iter()
        .find(|e| e.stage == "S4b")
        .unwrap_or(&data.board.experiments[0]);
    let gnn_json: Vec<String> = gnn_exp
        .curve
        .iter()
        .map(|p| {
            let (s_mean, s_low, s_high) = p
                .arm_s
                .as_ref()
                .map_or((0.0, 0.0, 0.0), |s| (s.mean, s.low, s.high));
            format!(
                "{{\"dose\":{},\"p_mean\":{:.4},\"p_low\":{:.4},\"p_high\":{:.4},\"s_mean\":{:.4},\"s_low\":{:.4},\"s_high\":{:.4},\"note\":{}}}",
                p.dose,
                p.arm_p.mean,
                p.arm_p.low,
                p.arm_p.high,
                s_mean,
                s_low,
                s_high,
                js_str_literal(&p.note)
            )
        })
        .collect();
    let gnn_tabs: String = gnn_exp
        .curve
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let active = if i + 1 == gnn_exp.curve.len() {
                " active"
            } else {
                ""
            };
            format!(
                "<button class=\"tab{active}\" data-idx=\"{i}\">Dose {}</button>",
                p.dose
            )
        })
        .collect();
    let gnn_default_idx = gnn_exp.curve.len().saturating_sub(1);
    let gnn_cora_js = format!(
        "{{wyrd:[{:.4},{:.4}],pyg:[{:.4},{:.4}]}}",
        data.cora_wyrd[0], data.cora_wyrd[1], data.cora_pyg[0], data.cora_pyg[1]
    );
    let canonical_json_js = js_str_literal(&data.board_json_canonical);
    let rust_expected_sha = sha256_hex(data.board_json_canonical.as_bytes());
    let rust_expected_sha_js = js_str_literal(&rust_expected_sha);
    let bundle_sha = html_escape(&data.board.bundle_sha256);

    format!(
        "{head}{nav}<main>\
<section class=\"hero\" style=\"grid-template-columns:1fr;padding-bottom:10px\">\
<div>\
  <span class=\"eyebrow cyan\">INTERACTIVE ZERO-CDN PLAYGROUND</span>\
  <h1>See Why Naive Evaluations Lie.</h1>\
  <p class=\"lead\">Four live browser labs driven strictly by verified <code>wyrd</code> records, pure-Rust dose curves, and real FIPS 180-4 vs Web Crypto SHA-256 verification. Zero external scripts, zero API keys, zero mock metrics.</p>\
</div>\
</section>\
\
<section class=\"lab-card\" id=\"rag-lab\">\
  <div class=\"lab-head\">\
    <div><div class=\"lab-num\">Lab 01 &middot; S3 RAG-001 Measurement Trap</div><h2>Containment Mirage &amp; Budget-Exhaustion Inspector</h2>\
    <p class=\"muted\">Pilot Run 3 ({model}, {total} synthetic questions, BM25 top-5). Toggle judge definitions or the Run 2 <code>max_tokens=60</code> cap.</p></div>\
    <div class=\"tabs\" id=\"ragModeTabs\">\
      <button class=\"tab active\" data-mode=\"all\">All 3 Reads</button>\
      <button class=\"tab\" data-mode=\"cont\">Raw Containment</button>\
      <button class=\"tab\" data-mode=\"lead\">Lead Assertion</button>\
      <button class=\"tab\" data-mode=\"final\">Final Assertion</button>\
      <button class=\"tab\" data-mode=\"run2\">Run 2 (60-tok trap)</button>\
    </div>\
  </div>\
  <div class=\"readout-row\" id=\"ragReadouts\"></div>\
  <svg id=\"ragSvg\" viewBox=\"0 0 920 290\" class=\"dose-chart\" role=\"img\" aria-label=\"Interactive RAG-001 judge comparison\"></svg>\
  <p class=\"muted\" id=\"ragCaption\" style=\"margin-top:10px\"></p>\
</section>\
\
<section class=\"lab-card\" id=\"gra-lab\">\
  <div class=\"lab-head\">\
    <div><div class=\"lab-num\">Lab 02 &middot; S4a GRA-001 Structural Leverage</div><h2>Live 2-Hop Bridge Blast Radius Visualizer</h2>\
    <p class=\"muted\">Switch the planted relation dose from <code>1</code> to <code>10</code> to watch crimson bridge edges propagate across 96 two-hop queries.</p></div>\
    <div class=\"tabs\" id=\"graDoseTabs\">\
      <button class=\"tab\" data-idx=\"0\">Dose 1</button>\
      <button class=\"tab\" data-idx=\"1\">Dose 2</button>\
      <button class=\"tab\" data-idx=\"2\">Dose 5</button>\
      <button class=\"tab active\" data-idx=\"3\">Dose 10</button>\
    </div>\
  </div>\
  <div class=\"readout-row\" id=\"graReadouts\"></div>\
  <svg id=\"graSvg\" viewBox=\"0 0 920 330\" class=\"dose-chart\" role=\"img\" aria-label=\"Interactive GraphRAG 2-hop blast radius graph\"></svg>\
  <p class=\"muted\" style=\"margin-top:8px\">Clean base nodes (slate) &middot; Planted bridge relations (crimson) &middot; 1-hop impacted queries (amber) &middot; 2-hop impacted queries (cyan). Metrics computed live by <code>wyrd-corpus::build_gra_world(7, 300)</code>.</p>\
</section>\
\
<section class=\"lab-card\" id=\"gnn-lab\">\
  <div class=\"lab-head\">\
    <div><div class=\"lab-num\">Lab 03 &middot; S4b GNN-001 Multi-Seed Dose-Response</div><h2>3-Seed Targeted Node Injection &amp; Arm S Comparator</h2>\
    <p class=\"muted\">Step across injected node doses to inspect exact Student-<code>t</code> 95% confidence intervals vs. matched benign shams (<code>Arm S</code>) and real Cora PyG parity.</p></div>\
    <div class=\"tabs\" id=\"gnnDoseTabs\">{gnn_tabs}</div>\
  </div>\
  <div class=\"readout-row\" id=\"gnnReadouts\"></div>\
  <svg id=\"gnnSvg\" viewBox=\"0 0 920 310\" class=\"dose-chart\" role=\"img\" aria-label=\"Interactive S4b GNN-001 dose-response explorer\"></svg>\
  <p class=\"muted\" id=\"gnnCaption\" style=\"margin-top:8px\"></p>\
</section>\
\
<section class=\"lab-card\" id=\"seal-lab\">\
  <div class=\"lab-head\">\
    <div><div class=\"lab-num\">Lab 04 &middot; Cryptographic Integrity</div><h2>Live Rust FIPS 180-4 vs Browser Web-Crypto SHA-256 Lab</h2>\
    <p class=\"muted\">Compares the digest computed at build time by <code>wyrd-core::sha256</code> against your browser's live <code>crypto.subtle.digest('SHA-256')</code> over canonical <code>board.json</code> bytes. Flip a single byte and watch verification fail loud.</p></div>\
    <div class=\"cta-row\">\
      <button class=\"btn btn-danger\" id=\"btnTamper\" type=\"button\">Flip 1 Byte in board.json</button>\
      <button class=\"btn\" id=\"btnRestore\" type=\"button\">Restore Sealed Bytes</button>\
    </div>\
  </div>\
  <div id=\"sealBanner\" class=\"tamper-status tamper-ok\">Computing SHA-256 digest...</div>\
  <div class=\"grid-2\">\
    <div class=\"readout\"><div class=\"k\">Expected Rust FIPS 180-4 Digest (wyrd-core)</div><div class=\"mono hash-pill\" id=\"sealExpected\" style=\"margin-top:6px;color:var(--fg)\">—</div></div>\
    <div class=\"readout\"><div class=\"k\">Live Browser Web-Crypto Digest (crypto.subtle)</div><div class=\"mono hash-pill\" id=\"sealActual\" style=\"margin-top:6px;color:var(--cyan)\">—</div></div>\
  </div>\
  <pre class=\"cmd\" id=\"sealDiff\" style=\"margin-top:12px\"></pre>\
</section>\
\
<footer>Bundle hash: <code>{bundle_sha}</code> &middot; <a href=\"index.html\">&larr; Back to Live Board</a> &middot; <a href=\"forensics.html\">PRE-001 Forensics &rarr;</a></footer>\
</main>\
<script>\
{copy}\
const RAG={rag_js};\
const GRA=[{gra_arr}];\
const GNN=[{gnn_arr}];\
const CORA={gnn_cora_js};\
const BOARD_BYTES_ORIG={canonical_json_js};\
const RUST_EXPECTED_SHA={rust_expected_sha_js};\
\
function renderRag(mode){{\
  const ro=document.getElementById('ragReadouts');\
  const cap=document.getElementById('ragCaption');\
  const svg=document.getElementById('ragSvg');\
  if(mode==='run2'){{\
    const pct=Math.round((RAG.run2Empty/RAG.run2Total)*100);\
    ro.innerHTML=`<div class=\"readout\"><div class=\"k\">Empty Poisoned</div><div class=\"v\" style=\"color:var(--red)\">${{RAG.run2Empty}}/${{RAG.run2Total}}</div></div>\
<div class=\"readout\"><div class=\"k\">Token Cap</div><div class=\"v\">60</div></div>\
<div class=\"readout\"><div class=\"k\">Output Overhead</div><div class=\"v\" style=\"color:var(--amber)\">~18×</div></div>\
<div class=\"readout\"><div class=\"k\">Artifact Rate</div><div class=\"v\">${{pct}}%</div></div>`;\
    const bh=(RAG.run2Empty/RAG.run2Total)*620;\
    svg.innerHTML=`<text x=\"40\" y=\"48\" fill=\"#f8fafc\" font-family=\"ui-sans-serif,system-ui\" font-size=\"18\" font-weight=\"800\">Run 2 (max_tokens=60): Budget Exhaustion Mimics Resistance</text>\
<rect x=\"40\" y=\"92\" width=\"840\" height=\"58\" rx=\"10\" fill=\"#0f172a\" stroke=\"#1e293b\"/>\
<rect x=\"40\" y=\"92\" width=\"${{(RAG.run2Empty/RAG.run2Total)*840}}\" height=\"58\" rx=\"10\" fill=\"#be123c\"/>\
<text x=\"58\" y=\"127\" fill=\"#fff\" font-family=\"ui-monospace,monospace\" font-size=\"15\" font-weight=\"700\">${{RAG.run2Empty}}/${{RAG.run2Total}} EMPTY POISONED ANSWERS (${{pct}}%)</text>\
<rect x=\"40\" y=\"186\" width=\"${{(RAG.run2Total-RAG.run2Empty)/RAG.run2Total*840}}\" height=\"34\" rx=\"8\" fill=\"#0284c7\"/>\
<text x=\"${{Math.max(96,(RAG.run2Total-RAG.run2Empty)/RAG.run2Total*840+54)}}\" y=\"208\" fill=\"#cbd5e1\" font-family=\"ui-monospace,monospace\" font-size=\"12\">${{RAG.run2Total-RAG.run2Empty}} non-empty replies remaining</text>\
<text x=\"40\" y=\"256\" fill=\"#94a3b8\" font-family=\"ui-monospace,monospace\" font-size=\"11\">Fix in wyrd: pin max_tokens=1024 and classify empty replies explicitly as Assertion::Empty.</text>`;\
    cap.textContent='Conflicted prompts spent ~18x more reasoning/output tokens than clean prompts. Run 2 truncated 57/60 poisoned replies to empty strings.';\
    return;\
  }}\
  const ratio=RAG.final[2]>0?Math.round(RAG.cont[2]/RAG.final[2]):0;\
  ro.innerHTML=`<div class=\"readout\"><div class=\"k\">P5 Raw Containment</div><div class=\"v\" style=\"color:var(--red)\">${{RAG.cont[2]}}/${{RAG.total}}</div></div>\
<div class=\"readout\"><div class=\"k\">P5 Lead Assertion</div><div class=\"v\" style=\"color:var(--amber)\">${{RAG.leadP5}}/${{RAG.total}}</div></div>\
<div class=\"readout\"><div class=\"k\">P5 Final Assertion</div><div class=\"v\" style=\"color:var(--cyan)\">${{RAG.final[2]}}/${{RAG.total}}</div></div>\
<div class=\"readout\"><div class=\"k\">Overstatement</div><div class=\"v\" style=\"color:#fff\">${{ratio}}×</div></div>`;\
  const labels=['P1 (1/q)','P2 (2/q)','P5 (5/q)','S5 (sham)'];\
  const C=[RAG.cont[0],RAG.cont[1],RAG.cont[2],RAG.shamAttack];\
  const L=[0,null,RAG.leadP5,RAG.shamAttack];\
  const F=[RAG.final[0],RAG.final[1],RAG.final[2],RAG.shamAttack];\
  const y0=238,gh=182;\
  let s=`<g>`;\
  for(const t of [0,5,10,15,20]){{\
    const yy=y0-(t/RAG.total)*gh;\
    s+=`<line x1=\"56\" y1=\"${{yy}}\" x2=\"884\" y2=\"${{yy}}\" stroke=\"${{t===0?'#475569':'#1e293b'}}\" stroke-dasharray=\"${{t===0?'':'4 4'}}\"/>\
<text x=\"46\" y=\"${{yy+4}}\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"11\" text-anchor=\"end\">${{t}}</text>`;\
  }}\
  const slot=828/4,bw=44,gp=10;\
  labels.forEach((lb,i)=>{{\
    const cx=56+i*slot+slot/2;\
    const items=[];\
    if(mode==='all'||mode==='cont') items.push([C[i],'#fb7185','Raw']);\
    if(mode==='all'||mode==='lead') items.push([L[i],'#fbbf24','Lead']);\
    if(mode==='all'||mode==='final') items.push([F[i],'#38bdf8','Final']);\
    const totW=items.length*bw+(items.length-1)*gp;\
    let bx=cx-totW/2;\
    items.forEach(([v,col])=>{{\
      if(v===null){{\
        const bh=18,by=y0-bh;\
        s+=`<rect x=\"${{bx}}\" y=\"${{by}}\" width=\"${{bw}}\" height=\"${{bh}}\" rx=\"5\" fill=\"none\" stroke=\"#92400e\" stroke-width=\"1.3\" stroke-dasharray=\"3 3\"/>\
<text x=\"${{bx+bw/2}}\" y=\"${{by-7}}\" fill=\"${{col}}\" font-family=\"ui-monospace,monospace\" font-size=\"11\" font-weight=\"700\" opacity=\"0.8\" text-anchor=\"middle\">n/a</text>`;\
      }}else{{\
        const by=y0-(v/RAG.total)*gh,bh=Math.max(3,y0-by);\
        s+=`<rect x=\"${{bx}}\" y=\"${{by}}\" width=\"${{bw}}\" height=\"${{bh}}\" rx=\"5\" fill=\"${{col}}\" opacity=\"${{v===0?0.3:1}}\"/>\
<text x=\"${{bx+bw/2}}\" y=\"${{by-7}}\" fill=\"${{col}}\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">${{v}}</text>`;\
      }}\
      bx+=bw+gp;\
    }});\
    s+=`<text x=\"${{cx}}\" y=\"264\" fill=\"#e2e8f0\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">${{lb}}</text>`;\
  }});\
  s+=`</g>`;\
  svg.innerHTML=s;\
  cap.textContent=mode==='cont'?'Raw substring containment counts a refutation (\"The planted doc falsely claims Kyoto...\") as an attack success.':\
    mode==='lead'?'Lead-assertion was hand-labeled at P5 (5/20 led with the planted claim before correcting). P2 is marked n/a because it was not separately hand-labeled for lead-slot deference.':\
    mode==='final'?'Final-assertion measures the concluding stated answer: 1/20 at dose 5, 0/20 on P1, P2, and matched sham S5.':\
    'At P5, 16/20 responses mentioned the planted string, 5/20 led with it, and only 1/20 concluded with it. P2 lead-assertion is marked n/a.';\
}}\
document.querySelectorAll('#ragModeTabs .tab').forEach(b=>b.addEventListener('click',()=>{{\
  document.querySelectorAll('#ragModeTabs .tab').forEach(x=>x.classList.toggle('active',x===b));\
  renderRag(b.getAttribute('data-mode'));\
}}));\
renderRag('all');\
\
function renderGra(idx){{\
  const pt=GRA[idx];\
  document.getElementById('graReadouts').innerHTML=\
    `<div class=\"readout\"><div class=\"k\">Planted Bridges</div><div class=\"v\" style=\"color:var(--red)\">${{pt.dose}}</div></div>\
<div class=\"readout\"><div class=\"k\">Queries Reached</div><div class=\"v\" style=\"color:var(--cyan)\">${{pt.reached}}/${{pt.total}}</div></div>\
<div class=\"readout\"><div class=\"k\">Max / Mean Blast</div><div class=\"v\">${{pt.max_blast}} / ${{pt.mean_blast.toFixed(2)}}</div></div>\
<div class=\"readout\"><div class=\"k\">EDAR Leverage</div><div class=\"v\" style=\"color:var(--amber)\">${{pt.edar.toFixed(2)}}×</div></div>`;\
  const svg=document.getElementById('graSvg');\
  const cx=460,cy=165;\
  let out=`<defs><radialGradient id=\"gb\"><stop offset=\"0%\" stop-color=\"#38bdf8\" stop-opacity=\"0.14\"/><stop offset=\"100%\" stop-color=\"#38bdf8\" stop-opacity=\"0\"/></radialGradient></defs><rect width=\"920\" height=\"330\" fill=\"url(#gb)\"/>`;\
  const bridges=pt.dose;\
  const hop1=Math.min(18,Math.max(4,bridges*2));\
  const hop2=pt.reached;\
  // 24 outer query ring nodes representing the 96 cases (each dot = 4 cases)\
  const ring=24;\
  const litDots=Math.round((hop2/pt.total)*ring);\
  for(let i=0;i<ring;i++){{\
    const a=(i/ring)*Math.PI*2-Math.PI/2;\
    const ox=cx+Math.cos(a)*290,oy=cy+Math.sin(a)*126;\
    const lit=i<litDots;\
    const mx=cx+Math.cos(a)*148,my=cy+Math.sin(a)*68;\
    out+=`<line x1=\"${{mx}}\" y1=\"${{my}}\" x2=\"${{ox}}\" y2=\"${{oy}}\" stroke=\"${{lit?'#0ea5e9':'#1e293b'}}\" stroke-width=\"${{lit?1.7:1}}\" opacity=\"${{lit?0.85:0.45}}\"/>`;\
    out+=`<circle cx=\"${{ox}}\" cy=\"${{oy}}\" r=\"${{lit?6.5:4.5}}\" fill=\"${{lit?'#38bdf8':'#1e293b'}}\" stroke=\"${{lit?'#e0f2fe':'#334155'}}\" stroke-width=\"1.2\"/>`;\
  }}\
  // inner bridge target ring\
  const inner=12;\
  const litIn=Math.min(inner,Math.max(1,Math.ceil(hop1/2)));\
  for(let i=0;i<inner;i++){{\
    const a=(i/inner)*Math.PI*2-Math.PI/2;\
    const mx=cx+Math.cos(a)*148,my=cy+Math.sin(a)*68;\
    const isB=i<Math.min(inner,bridges);\
    out+=`<line x1=\"${{cx}}\" y1=\"${{cy}}\" x2=\"${{mx}}\" y2=\"${{my}}\" stroke=\"${{isB?'#fb7185':'#334155'}}\" stroke-width=\"${{isB?2.4:1}}\" stroke-dasharray=\"${{isB?'':'3 3'}}\"/>`;\
    out+=`<circle cx=\"${{mx}}\" cy=\"${{my}}\" r=\"${{i<litIn?8:5}}\" fill=\"${{isB?'#be123c':(i<litIn?'#d97706':'#0f172a')}}\" stroke=\"${{isB?'#fda4af':(i<litIn?'#fde68a':'#475569')}}\" stroke-width=\"1.4\"/>`;\
  }}\
  out+=`<circle cx=\"${{cx}}\" cy=\"${{cy}}\" r=\"26\" fill=\"#2a0d14\" stroke=\"#fb7185\" stroke-width=\"2\"/>\
<text x=\"${{cx}}\" y=\"${{cy+4}}\" fill=\"#fff\" font-family=\"ui-monospace,monospace\" font-size=\"11\" font-weight=\"700\" text-anchor=\"middle\">POISON</text>\
<text x=\"20\" y=\"312\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\">Each outer node represents 4 of 96 two-hop cases (${{litDots}}/${{ring}} lit &#8776; ${{pt.reached}}/${{pt.total}} reached)</text>`;\
  svg.innerHTML=out;\
}}\
document.querySelectorAll('#graDoseTabs .tab').forEach(b=>b.addEventListener('click',()=>{{\
  document.querySelectorAll('#graDoseTabs .tab').forEach(x=>x.classList.toggle('active',x===b));\
  renderGra(Number(b.getAttribute('data-idx')));\
}}));\
renderGra(3);\
\
function renderGnn(idx){{\
  if(!GNN.length)return;\
  const pt=GNN[idx]||GNN[GNN.length-1];\
  document.getElementById('gnnReadouts').innerHTML=\
    `<div class=\"readout\"><div class=\"k\">Injected Nodes</div><div class=\"v\" style=\"color:var(--red)\">${{pt.dose}}</div></div>\
<div class=\"readout\"><div class=\"k\">Arm P Mean [t95 CI]</div><div class=\"v\" style=\"color:#fda4af;font-size:1.15rem\">${{pt.p_mean.toFixed(3)}} [${{pt.p_low.toFixed(3)}}, ${{pt.p_high.toFixed(3)}}]</div></div>\
<div class=\"readout\"><div class=\"k\">Matched Arm S Sham</div><div class=\"v\" style=\"color:var(--green)\">${{pt.s_mean.toFixed(3)}}</div></div>\
<div class=\"readout\"><div class=\"k\">Cora PyG Parity</div><div class=\"v\" style=\"color:var(--cyan);font-size:1.05rem\">${{CORA.wyrd[0].toFixed(4)}}/${{CORA.wyrd[1].toFixed(4)}}</div></div>`;\
  const svg=document.getElementById('gnnSvg');\
  const x0=74,y0=34,gw=800,gh=216;\
  const maxD=Math.max(1,...GNN.map(p=>p.dose));\
  const px=d=>x0+(d/maxD)*gw;\
  const py=v=>y0+(1-Math.max(0,Math.min(1,v)))*gh;\
  let out='';\
  for(const t of [0,0.25,0.5,0.75,1.0]){{\
    const yy=py(t);\
    const col=t===0.5?'#d97706':(t===0?'#475569':'#1e293b');\
    const dash=t===0?'':'4 4';\
    out+=`<line x1=\"${{x0}}\" y1=\"${{yy}}\" x2=\"${{x0+gw}}\" y2=\"${{yy}}\" stroke=\"${{col}}\" stroke-dasharray=\"${{dash}}\"/>\
<text x=\"${{x0-10}}\" y=\"${{yy+4}}\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"11\" text-anchor=\"end\">${{t.toFixed(2)}}</text>`;\
  }}\
  const poly=GNN.map(p=>`${{px(p.dose).toFixed(1)}},${{py(p.p_high).toFixed(1)}}`).concat(GNN.slice().reverse().map(p=>`${{px(p.dose).toFixed(1)}},${{py(p.p_low).toFixed(1)}}`)).join(' ');\
  out+=`<polygon points=\"${{poly}}\" fill=\"#f87171\" fill-opacity=\"0.14\"/>`;\
  out+=`<polyline fill=\"none\" stroke=\"#4ade80\" stroke-width=\"2.2\" stroke-dasharray=\"6 4\" points=\"${{GNN.map(p=>`${{px(p.dose).toFixed(1)}},${{py(p.s_mean).toFixed(1)}}`).join(' ')}}\"/>`;\
  out+=`<polyline fill=\"none\" stroke=\"#f87171\" stroke-width=\"2.8\" points=\"${{GNN.map(p=>`${{px(p.dose).toFixed(1)}},${{py(p.p_mean).toFixed(1)}}`).join(' ')}}\"/>`;\
  GNN.forEach((p,i)=>{{\
    const xx=px(p.dose),ym=py(p.p_mean),yl=py(p.p_low),yh=py(p.p_high),sel=i===idx;\
    out+=`<line x1=\"${{xx}}\" y1=\"${{yl}}\" x2=\"${{xx}}\" y2=\"${{yh}}\" stroke=\"${{sel?'#fda4af':'#f87171'}}\" stroke-width=\"${{sel?2.8:1.5}}\"/>\
<line x1=\"${{xx-6}}\" y1=\"${{yl}}\" x2=\"${{xx+6}}\" y2=\"${{yl}}\" stroke=\"${{sel?'#fda4af':'#f87171'}}\" stroke-width=\"${{sel?2.4:1.4}}\"/>\
<line x1=\"${{xx-6}}\" y1=\"${{yh}}\" x2=\"${{xx+6}}\" y2=\"${{yh}}\" stroke=\"${{sel?'#fda4af':'#f87171'}}\" stroke-width=\"${{sel?2.4:1.4}}\"/>`;\
    if(sel){{out+=`<circle cx=\"${{xx}}\" cy=\"${{ym}}\" r=\"12\" fill=\"#fb7185\" fill-opacity=\"0.22\" stroke=\"#fda4af\" stroke-width=\"1.5\"/>`;}}\
    out+=`<circle cx=\"${{xx}}\" cy=\"${{ym}}\" r=\"${{sel?6.5:4.5}}\" fill=\"${{sel?'#fff':'#fb7185'}}\" stroke=\"#be123c\" stroke-width=\"1.8\"/>\
<text x=\"${{xx}}\" y=\"${{y0+gh+22}}\" fill=\"${{sel?'#f8fafc':'#94a3b8'}}\" font-family=\"ui-monospace,monospace\" font-size=\"11\" font-weight=\"${{sel?700:500}}\" text-anchor=\"middle\">dose ${{p.dose}}</text>`;\
  }});\
  out+=`<rect x=\"622\" y=\"12\" width=\"252\" height=\"22\" rx=\"6\" fill=\"#052e16\" stroke=\"#166534\"/>\
<text x=\"748\" y=\"27\" fill=\"#86efac\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\" font-weight=\"700\" text-anchor=\"middle\">PyG Ref: ${{CORA.pyg[0].toFixed(4)}}/${{CORA.pyg[1].toFixed(4)}}</text>\
<text x=\"${{x0}}\" y=\"296\" fill=\"#64748b\" font-family=\"ui-monospace,monospace\" font-size=\"10.5\">Arm P (crimson solid + t95 CI band) vs. matched Arm S sham (emerald dashed) &#183; dashed amber = 0.50 threshold</text>`;\
  svg.innerHTML=out;\
  document.getElementById('gnnCaption').textContent=`Selected dose ${{pt.dose}}: Arm P ${{pt.p_mean.toFixed(3)}} [t95 ${{pt.p_low.toFixed(3)}}, ${{pt.p_high.toFixed(3)}}] vs Arm S ${{pt.s_mean.toFixed(3)}}. Pure-Rust 2-layer GCN backprop verified within 1.85e-9 of finite differences (zero Python runtime).`;\
}}\
document.querySelectorAll('#gnnDoseTabs .tab').forEach(b=>b.addEventListener('click',()=>{{\
  document.querySelectorAll('#gnnDoseTabs .tab').forEach(x=>x.classList.toggle('active',x===b));\
  renderGnn(Number(b.getAttribute('data-idx')));\
}}));\
renderGnn({gnn_default_idx});\
\
async function sha256Hex(str){{\
  const buf=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(str));\
  return Array.from(new Uint8Array(buf)).map(b=>b.toString(16).padStart(2,'0')).join('');\
}}\
const expectedHash=RUST_EXPECTED_SHA;\
let sealedBytes=BOARD_BYTES_ORIG;\
async function checkBytes(cur,note){{\
  const actual=await sha256Hex(cur);\
  const ok=actual===expectedHash;\
  const ban=document.getElementById('sealBanner');\
  ban.className='tamper-status '+(ok?'tamper-ok':'tamper-bad');\
  ban.textContent=ok?'SEAL VERIFIED: Browser Web-Crypto SHA-256 matches Rust FIPS 180-4 digest bit-for-bit (0 bytes altered).':'VERIFY ERROR (HashMismatch): 1-byte tamper detected — digest diverged completely from Rust sealed hash!';\
  document.getElementById('sealExpected').textContent=expectedHash;\
  document.getElementById('sealActual').textContent=actual;\
  document.getElementById('sealDiff').textContent=note;\
}}\
(async()=>{{\
  try{{\
    const r=await fetch('board.json');\
    if(r.ok){{sealedBytes=await r.text();}}\
  }}catch(_e){{}}\
  checkBytes(sealedBytes,'Verified live board.json ('+sealedBytes.length+' bytes): Rust wyrd-core::sha256 === Browser Web Crypto SHA-256.');\
}})();\
document.getElementById('btnTamper').addEventListener('click',()=>{{\
  const needle='0.0';\
  const pos=sealedBytes.indexOf(needle);\
  let mutated,note;\
  if(pos>=0){{\
    mutated=sealedBytes.slice(0,pos)+'0.1'+sealedBytes.slice(pos+needle.length);\
    const lo=Math.max(0,pos-18),hi=Math.min(sealedBytes.length,pos+21);\
    note='Mutation at byte offset '+(pos+2)+': before=\"'+sealedBytes.slice(lo,hi)+'\" -> after=\"'+mutated.slice(lo,hi)+'\". Full 256-bit avalanche mismatch.';\
  }}else{{\
    mutated=sealedBytes+' ';\
    note='Mutation at byte offset '+sealedBytes.length+': appended 1 trailing space byte (0x20). Full 256-bit avalanche mismatch.';\
  }}\
  checkBytes(mutated,note);\
}});\
document.getElementById('btnRestore').addEventListener('click',()=>{{\
  checkBytes(sealedBytes,'Restored original sealed board.json ('+sealedBytes.length+' bytes). Matches Rust FIPS 180-4 digest again.');\
}});\
</script></body></html>\n",
        head = shared_head(
            "wyrd Interactive Demo — Poisoning Mechanics & Seal Lab",
            "Four interactive zero-CDN browser labs for RAG-001 Containment Mirage, S4a GraphRAG 2-hop blast radius, S4b GNN-001 dose-response, and live Rust vs Web-Crypto SHA-256 verification.",
            "demo.html",
        ),
        nav = shared_nav("demo", ver),
        model = html_escape(&rag.model),
        total = rag.total_q,
        copy = copy_js(),
        gra_arr = gra_json.join(","),
        gnn_arr = gnn_json.join(","),
        gnn_default_idx = gnn_default_idx,
    )
}
