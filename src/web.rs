//! Trilingual page + request routing for ARA 1523 (EN default, PT, ES).
use crate::json::{parse_input, result_json};
use crate::nucleo::{analyze, demo_input};

pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1523 — Neighbor Dispute Mediator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#4ade8033,transparent),radial-gradient(800px 500px at 110% 110%,#4ade8022,transparent),#0b0d12;color:#f4f1ea}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8e2d4;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#4ade80,#ffffff);color:#171207}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#cfc8b8;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(280px,440px) 1fr;gap:18px;margin-top:22px}@media(max-width:840px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);margin-top:18px}.grid .card{margin-top:0}
.big{font-size:72px;font-weight:800;line-height:1;color:#4ade80}.big small{font-size:22px;color:#cfc8b8}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px}.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#cfc8b8;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.row{padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #4ade80}
.row .top{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between}.row p{margin:6px 0;color:#cfc8b8}
.tag{border:1px solid #4ade80;color:#4ade80;border-radius:999px;padding:2px 10px;font-size:13px;font-weight:700;white-space:nowrap}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;margin-top:8px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#4ade80,#fff)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0d0f14;color:#f4f1ea;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#4ade80,#ffffff);color:#171207;cursor:pointer;margin-top:12px}
.note{color:#bdb4a0;font-size:14px;line-height:1.55;margin-top:16px}ul{line-height:1.6;padding-left:20px}
.fencewrap{background:linear-gradient(180deg,#0d2417,#08150e);border:1px solid #4ade8055;border-radius:18px;padding:18px;box-shadow:inset 0 0 40px #0009}.fence{display:flex;gap:8px;justify-content:center;margin:14px 0}.fence span{width:22px;height:96px;border-radius:10px 10px 4px 4px;background:linear-gradient(180deg,#4ade8066,#14532d);border:1px solid #4ade8055}.bubble{width:fit-content;padding:8px 18px;border-radius:999px;background:#ffffff14;border:1px solid #4ade8066;color:#bbf7d0;font-weight:800}.b2{margin-left:auto}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1523</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div class="fencewrap"><div class="bubble b1">…</div><div class="fence"><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span></div><div class="bubble b2">…</div></div>
<p class="note" data-i18n="score"></p><div class="big"><span id="score">–</span><small>/100</small></div>
<div class="bar"><i id="scorebar" style="width:0%"></i></div></section>
<section class="card"><h2 data-i18n="metrics"></h2><div class="kpis" id="kpis"></div>
<h2 data-i18n="warnings"></h2><ul id="warnings"></ul>
<h2 data-i18n="steps"></h2><ul id="steps"></ul></section>
</div>
<section class="card"><h2 data-i18n="items"></h2><div id="items"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" aria-label="JSON"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p><p class="note" data-i18n="footer"></p>
</div>
<script id="i18n-data" type="application/json">{"en": {"title": "Neighbor Dispute Mediator", "subtitle": "A fence-line dialogue planner: stage the next step — document, calm talk, written note, mediation, formal route — with calm scripts for each. Private and offline.", "hero": "Fence-line dialogue", "score": "Score", "metrics": "Indicators", "items": "Items", "warnings": "Warnings", "steps": "Next steps", "try": "Try your own data", "tryhint": "Paste JSON like the example (issue, severity, attempts, evidence) and plan locally.", "run": "Analyze locally", "limits": "Honest limits: a planning aid with generic scripts, not legal advice and not a mediator. Rules on noise, common areas and fines vary by condominium and municipality. If there is any threat or safety risk, contact local authorities instead of confronting; for formal disputes consult a qualified professional or mediation service.", "ok": "Analysis updated.", "err": "Invalid JSON or data.", "none": "None.", "footer": "Local and private · 127.0.0.1 only · no external network", "severity": "Severity /5", "attempts": "Attempts so far", "evidence": "Evidence items", "relationship": "Relationship /5", "readiness": "Readiness", "done_s": "done", "recommended_s": "recommended next", "later_s": "later", "urgent_s": "urgent", "document": "Document facts with dates", "calm_talk": "Calm face-to-face talk", "written_note": "Polite written note", "mediation": "Mediation (condo or community)", "formal_route": "Formal route (administration/court)", "safety_first": "Safety first: with threats or risk, contact local authorities — do not confront.", "gather_evidence": "Gather dated evidence before escalating.", "avoid_escalation": "Keep the tone factual; avoid threats and retaliation.", "check_rules": "Check condominium/municipal rules for this category.", "script_open": "Script — open: “Hi, can we talk for two minutes about something small?”", "script_fact": "Script — fact: “On Saturday the music went past 22:00 and my kids woke up.”", "script_request": "Script — request: “Could we keep it down after 22:00? I would really appreciate it.”", "script_close": "Script — close: “Thanks for hearing me — let me know if anything on my side bothers you too.”"}, "pt": {"title": "Mediador de Conflitos entre Vizinhos", "subtitle": "Um planejador de diálogo na cerca: organize o próximo passo — documentar, conversa calma, bilhete escrito, mediação, via formal — com roteiros calmos para cada etapa. Privado e offline.", "hero": "Diálogo na cerca", "score": "Pontuação", "metrics": "Indicadores", "items": "Itens", "warnings": "Alertas", "steps": "Próximos passos", "try": "Teste com seus dados", "tryhint": "Cole JSON como o exemplo (problema, gravidade, tentativas, evidências) e planeje localmente.", "run": "Analisar localmente", "limits": "Limites honestos: ajuda de planejamento com roteiros genéricos, não é aconselhamento jurídico nem um mediador. Regras de barulho, áreas comuns e multas variam por condomínio e município. Se houver ameaça ou risco à segurança, procure as autoridades locais em vez de confrontar; para disputas formais consulte um profissional qualificado ou serviço de mediação.", "ok": "Análise atualizada.", "err": "JSON ou dados inválidos.", "none": "Nenhum.", "footer": "Local e privado · só 127.0.0.1 · sem rede externa", "severity": "Gravidade /5", "attempts": "Tentativas até aqui", "evidence": "Evidências", "relationship": "Relação /5", "readiness": "Prontidão", "done_s": "feito", "recommended_s": "próximo recomendado", "later_s": "depois", "urgent_s": "urgente", "document": "Documentar fatos com datas", "calm_talk": "Conversa calma cara a cara", "written_note": "Bilhete educado por escrito", "mediation": "Mediação (condomínio ou comunitária)", "formal_route": "Via formal (administração/justiça)", "safety_first": "Segurança primeiro: com ameaças ou risco, procure as autoridades locais — não confronte.", "gather_evidence": "Reúna evidências com datas antes de escalar.", "avoid_escalation": "Mantenha o tom factual; evite ameaças e retaliação.", "check_rules": "Confira as regras do condomínio/município para esta categoria.", "script_open": "Roteiro — abrir: “Oi, podemos conversar dois minutos sobre uma coisinha?”", "script_fact": "Roteiro — fato: “No sábado a música passou das 22h e meus filhos acordaram.”", "script_request": "Roteiro — pedido: “Dá para baixar depois das 22h? Eu agradeceria muito.”", "script_close": "Roteiro — fechar: “Obrigado por me ouvir — me avise se algo do meu lado incomodar também.”"}, "es": {"title": "Mediador de Conflictos entre Vecinos", "subtitle": "Un planificador de diálogo en la cerca: ordena el siguiente paso — documentar, charla tranquila, nota escrita, mediación, vía formal — con guiones tranquilos para cada etapa. Privado y sin conexión.", "hero": "Diálogo en la cerca", "score": "Puntuación", "metrics": "Indicadores", "items": "Elementos", "warnings": "Avisos", "steps": "Próximos pasos", "try": "Prueba con tus datos", "tryhint": "Pega JSON como el ejemplo (problema, gravedad, intentos, evidencias) y planifica localmente.", "run": "Analizar localmente", "limits": "Límites honestos: ayuda de planificación con guiones genéricos, no es asesoramiento jurídico ni un mediador. Las reglas de ruido, zonas comunes y multas varían según el condominio y el municipio. Si hay amenaza o riesgo para la seguridad, contacta a las autoridades locales en lugar de confrontar; para disputas formales consulta a un profesional cualificado o servicio de mediación.", "ok": "Análisis actualizado.", "err": "JSON o datos no válidos.", "none": "Ninguno.", "footer": "Local y privado · solo 127.0.0.1 · sin red externa", "severity": "Gravedad /5", "attempts": "Intentos hasta ahora", "evidence": "Evidencias", "relationship": "Relación /5", "readiness": "Preparación", "done_s": "hecho", "recommended_s": "siguiente recomendado", "later_s": "después", "urgent_s": "urgente", "document": "Documentar hechos con fechas", "calm_talk": "Charla tranquila cara a cara", "written_note": "Nota educada por escrito", "mediation": "Mediación (condominio o comunitaria)", "formal_route": "Vía formal (administración/juzgado)", "safety_first": "Seguridad primero: con amenazas o riesgo, contacta a las autoridades locales — no confrontes.", "gather_evidence": "Reúne evidencias con fechas antes de escalar.", "avoid_escalation": "Mantén un tono factual; evita amenazas y represalias.", "check_rules": "Revisa las reglas del condominio/municipio para esta categoría.", "script_open": "Guion — abrir: “Hola, ¿podemos hablar dos minutos de algo pequeño?”", "script_fact": "Guion — hecho: “El sábado la música pasó de las 22:00 y mis hijos se despertaron.”", "script_request": "Guion — petición: “¿Podríamos bajarla después de las 22:00? Te lo agradecería mucho.”", "script_close": "Guion — cerrar: “Gracias por escucharme — avísame si algo de mi lado también molesta.”"}}</script>
<script>
const I18N=JSON.parse(document.getElementById("i18n-data").textContent);
let lang=localStorage.getItem("ara1523-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data;
 document.getElementById("score").textContent=d.score;
 document.getElementById("scorebar").style.width=Math.max(0,Math.min(100,d.score))+"%";
 document.getElementById("kpis").innerHTML=d.metrics.map(m=>'<div class="kpi"><span>'+esc(t[m.label]||m.label)+'</span><b>'+esc(m.value)+'</b></div>').join("");
 document.getElementById("warnings").innerHTML=d.warnings.length?d.warnings.map(w=>"<li>"+esc(t[w]||w)+"</li>").join(""):"<li>"+esc(t.none)+"</li>";
 document.getElementById("steps").innerHTML=d.steps.length?d.steps.map(w=>"<li>"+esc(t[w]||w)+"</li>").join(""):"<li>"+esc(t.none)+"</li>";
 document.getElementById("items").innerHTML=d.items.map(it=>'<div class="row"><div class="top"><strong>'+esc(t[it.title]||it.title)+'</strong><span class="tag">'+esc(t[it.status]||it.status)+'</span></div><p>'+esc(it.detail)+'</p><div class="bar"><i style="width:'+Math.max(0,Math.min(100,it.value))+'%"></i></div></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1523-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/mediate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"issue": "Loud music after 22:00 on weekends", "category": "noise", "severity": 3, "attempts": 1, "evidence_items": 4, "relationship": 4, "safety_risk": false},null,2);
apply();
</script></body></html>
"#;

pub fn handle_request(req: &str) -> String {
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
    let (code, ctype, payload) = match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            "{\"ok\":true,\"agente\":\"ara1523\",\"porta\":15230}".to_string()),
        ("GET", "/api/demo") => (200, "application/json",
            result_json(&analyze(&demo_input()).unwrap())),
        ("POST", "/api/mediate") => match parse_input(body).and_then(|i| analyze(&i)) {
            Ok(res) => (200, "application/json", result_json(&res)),
            Err(e) => (400, "text/plain", e),
        },
        _ => (404, "text/plain", "not found".to_string()),
    };
    format!("HTTP/1.1 {} X\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, payload.len(), payload)
}
