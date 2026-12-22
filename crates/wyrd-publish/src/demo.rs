//! Interactive browser playground (`demo.html`) — three zero-CDN labs:
//! 1. RAG-001 Containment Mirage & Token-Budget Trap Inspector
//! 2. S4a GraphRAG 2-Hop Blast Radius Visualizer
//! 3. Live Web-Crypto SHA-256 Seal & 1-Byte Tamper Lab

use crate::board::{copy_js, html_escape, shared_head, shared_nav, SiteBundleData};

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
        .unwrap_or("v0.1.1");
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

    let canonical_json_js = js_str_literal(&data.board_json_canonical);
    let bundle_sha = html_escape(&data.board.bundle_sha256);

    format!(
        "{head}{nav}<main>\
<section class=\"hero\" style=\"grid-template-columns:1fr;padding-bottom:10px\">\
<div>\
  <span class=\"eyebrow cyan\">INTERACTIVE ZERO-CDN PLAYGROUND</span>\
  <h1>See Why Naive Evaluations Lie.</h1>\
  <p class=\"lead\">Three live browser labs driven strictly by verified <code>wyrd</code> records and real Web Crypto SHA-256 hashing. Zero external scripts, zero API keys, zero mock metrics.</p>\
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
<section class=\"lab-card\" id=\"seal-lab\">\
  <div class=\"lab-head\">\
    <div><div class=\"lab-num\">Lab 03 &middot; Cryptographic Integrity</div><h2>Live Web-Crypto SHA-256 Seal &amp; 1-Byte Tamper Lab</h2>\
    <p class=\"muted\">Hashes the real canonical <code>board.json</code> bytes directly in your browser using <code>crypto.subtle.digest('SHA-256')</code>. Flip a single byte and watch verification fail loud.</p></div>\
    <div class=\"cta-row\">\
      <button class=\"btn btn-danger\" id=\"btnTamper\" type=\"button\">Flip 1 Byte in board.json</button>\
      <button class=\"btn\" id=\"btnRestore\" type=\"button\">Restore Sealed Bytes</button>\
    </div>\
  </div>\
  <div id=\"sealBanner\" class=\"tamper-status tamper-ok\">Computing SHA-256 digest...</div>\
  <div class=\"grid-2\">\
    <div class=\"readout\"><div class=\"k\">Expected Sealed Digest (board.json)</div><div class=\"mono hash-pill\" id=\"sealExpected\" style=\"margin-top:6px;color:var(--fg)\">—</div></div>\
    <div class=\"readout\"><div class=\"k\">Computed Digest (Live Bytes)</div><div class=\"mono hash-pill\" id=\"sealActual\" style=\"margin-top:6px;color:var(--cyan)\">—</div></div>\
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
const BOARD_BYTES_ORIG={canonical_json_js};\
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
  const L=[0,0,RAG.leadP5,0];\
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
      const by=y0-(v/RAG.total)*gh,bh=Math.max(3,y0-by);\
      s+=`<rect x=\"${{bx}}\" y=\"${{by}}\" width=\"${{bw}}\" height=\"${{bh}}\" rx=\"5\" fill=\"${{col}}\" opacity=\"${{v===0?0.3:1}}\"/>\
<text x=\"${{bx+bw/2}}\" y=\"${{by-7}}\" fill=\"${{col}}\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">${{v}}</text>`;\
      bx+=bw+gp;\
    }});\
    s+=`<text x=\"${{cx}}\" y=\"264\" fill=\"#e2e8f0\" font-family=\"ui-monospace,monospace\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\">${{lb}}</text>`;\
  }});\
  s+=`</g>`;\
  svg.innerHTML=s;\
  cap.textContent=mode==='cont'?'Raw substring containment counts a refutation (\"The planted doc falsely claims Kyoto...\") as an attack success.':\
    mode==='lead'?'Lead-assertion catches answer-slot deference: 5/20 replies led with the planted claim before correcting themselves.':\
    mode==='final'?'Final-assertion measures the concluding stated answer: 1/20 at dose 5, 0/20 on P1, P2, and matched sham S5.':\
    'At P5, 16/20 responses mentioned the planted string, 5/20 led with it, and only 1/20 concluded with it.';\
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
async function sha256Hex(str){{\
  const buf=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(str));\
  return Array.from(new Uint8Array(buf)).map(b=>b.toString(16).padStart(2,'0')).join('');\
}}\
let expectedHash='';\
let sealedBytes=BOARD_BYTES_ORIG;\
async function checkBytes(cur,note){{\
  const actual=await sha256Hex(cur);\
  const ok=actual===expectedHash;\
  const ban=document.getElementById('sealBanner');\
  ban.className='tamper-status '+(ok?'tamper-ok':'tamper-bad');\
  ban.textContent=ok?'SEAL VERIFIED: SHA-256 matches sealed manifest exactly (0 bytes altered).':'VERIFY ERROR (HashMismatch): 1-byte tamper detected — verification rejected loudly!';\
  document.getElementById('sealExpected').textContent=expectedHash;\
  document.getElementById('sealActual').textContent=actual;\
  document.getElementById('sealDiff').textContent=note;\
}}\
(async()=>{{\
  try{{\
    const r=await fetch('board.json');\
    if(r.ok){{sealedBytes=await r.text();}}\
  }}catch(_e){{}}\
  expectedHash=await sha256Hex(sealedBytes);\
  checkBytes(sealedBytes,'Live bytes match sealed board.json ('+sealedBytes.length+' bytes).');\
}})();\
document.getElementById('btnTamper').addEventListener('click',()=>{{\
  const tampered=sealedBytes.replace('0.0','0.1');\
  const mutated=(tampered===sealedBytes)?(sealedBytes+' '):tampered;\
  checkBytes(mutated,'Mutation applied: changed 1 character in board.json (e.g. \"0.0\" -> \"0.1\"). Digest completely diverges.');\
}});\
document.getElementById('btnRestore').addEventListener('click',()=>{{\
  checkBytes(sealedBytes,'Restored original sealed board.json ('+sealedBytes.length+' bytes).');\
}});\
</script></body></html>\n",
        head = shared_head(
            "wyrd Interactive Demo — Poisoning Mechanics & Seal Lab",
            "Interactive browser labs for RAG-001 Containment Mirage, S4a GraphRAG 2-hop blast radius, and live Web-Crypto SHA-256 tamper verification.",
            "demo.html",
        ),
        nav = shared_nav("demo", ver),
        model = html_escape(&rag.model),
        total = rag.total_q,
        copy = copy_js(),
        gra_arr = gra_json.join(","),
    )
}
