use crate::json;
use crate::nucleo::{build_plan, demo_request, plan_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19070;
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1907 — Sourdough Starter Tracker</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#facc1533,transparent),radial-gradient(820px 520px at 112% 112%,#fb923c2b,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#facc15,#fb923c);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:32px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #facc15}
.row.warn{border-left-color:#f87171}.row.best{border-left-color:#fb923c;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#facc15,#fb923c);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
.big{font-size:clamp(44px,7vw,72px);font-weight:800;line-height:1}
.jar-card{margin-top:20px;background:linear-gradient(160deg,rgba(250,204,21,.18),rgba(255,255,255,.05))}
.jarwrap{display:flex;flex-wrap:wrap;gap:22px;align-items:stretch}
.jar{flex:0 1 240px;min-height:300px;border:3px solid #facc1599;border-radius:26px;position:relative;overflow:hidden;background:rgba(0,0,0,.3)}
.jar .lid{height:20px;background:linear-gradient(90deg,#facc15,#fb923c)}
.jar .fill{position:absolute;left:0;right:0;bottom:0;background:linear-gradient(180deg,#fde68a,#facc15aa);transition:height .8s ease}
.jar .mark{position:absolute;right:8px;color:#fde68a;font-weight:800;font-size:14px;border-top:2px solid #fb923c;padding-top:2px;min-width:34px;text-align:right}
.curve{flex:1 1 300px;min-width:260px;display:flex;align-items:flex-end;gap:4px;min-height:300px}
.curve .bar{flex:1;background:linear-gradient(180deg,#facc15,#fb923c);border-radius:6px 6px 2px 2px;min-width:6px}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1907</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card jar-card"><h2 data-i18n="hero"></h2>
<div class="jarwrap"><div class="jar"><div class="lid"></div><div class="fill" id="fill"></div>
<span class="mark" style="top:22%">3×</span><span class="mark" style="top:48%">2×</span><span class="mark" style="top:74%">1×</span></div>
<div class="curve" id="curve"></div></div>
<h2 data-i18n="schedule"></h2><div id="sched"></div></section>
<div class="kpis"><div class="kpi"><span data-i18n="flour"></span><b id="k-flour">–</b></div><div class="kpi"><span data-i18n="water"></span><b id="k-water">–</b></div><div class="kpi"><span data-i18n="total"></span><b id="k-total">–</b></div><div class="kpi"><span data-i18n="peak"></span><b id="k-peak">–</b></div><div class="kpi"><span data-i18n="verdict"></span><b id="k-verdict">–</b></div></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en": {"title": "Sourdough Starter Tracker", "subtitle": "Feeding, rise and bake planner for your starter jar — private and offline.", "hero": "Starter jar · rise marks", "schedule": "Bake-day schedule", "flour": "Flour to add", "water": "Water to add", "total": "Total after feed", "peak": "Peak in", "peak_at": "Peak at", "verdict": "Verdict", "hours": "h", "rising": "rising", "ready": "ready to bake", "past_peak": "past peak, feed again", "sluggish": "sluggish, keep warm", "feed_starter": "feed starter", "mix": "mix dough", "shape": "shape, start proof", "bake": "bake", "try": "Plan your feed", "tryhint": "Paste JSON like the example (starter_g, ratio_flour, ratio_water, temp_c, feed_at, bake_at, observed_rise_pct, hours_since_feed) and plan locally.", "run": "Build plan", "ok": "Plan updated.", "err": "Invalid JSON or feeding data.", "limits": "Honest limits: the rise model is a rule of thumb (about 2x slower per 10 °C colder). Your starter, flour and kitchen differ — trust the jar marks, smell and float test over any clock."}, "pt": {"title": "Acompanhador de Levain", "subtitle": "Alimentação, crescimento e plano de fornada para seu pote de levain — privado e offline.", "hero": "Pote de levain · marcas de crescimento", "schedule": "Cronograma do dia de fornada", "flour": "Farinha a adicionar", "water": "Água a adicionar", "total": "Total após alimentar", "peak": "Pico em", "peak_at": "Pico às", "verdict": "Veredito", "hours": "h", "rising": "crescendo", "ready": "pronto para assar", "past_peak": "passou do pico, alimente de novo", "sluggish": "lento, mantenha aquecido", "feed_starter": "alimentar o levain", "mix": "misturar a massa", "shape": "modelar, iniciar fermentação final", "bake": "assar", "try": "Planeje a alimentação", "tryhint": "Cole JSON como o exemplo (starter_g, ratio_flour, ratio_water, temp_c, feed_at, bake_at, observed_rise_pct, hours_since_feed) e planeje localmente.", "run": "Montar plano", "ok": "Plano atualizado.", "err": "JSON ou dados de alimentação inválidos.", "limits": "Limites honestos: o modelo de crescimento é regra prática (cerca de 2x mais lento a cada 10 °C mais frio). Seu levain, farinha e cozinha diferem — confie nas marcas do pote, no cheiro e no teste de flutuação mais que em qualquer relógio."}, "es": {"title": "Seguimiento de Masa Madre", "subtitle": "Alimentación, crecimiento y plan de horneado para tu frasco de masa madre — privado y sin conexión.", "hero": "Frasco de masa madre · marcas de crecimiento", "schedule": "Cronograma del día de horneado", "flour": "Harina a añadir", "water": "Agua a añadir", "total": "Total tras alimentar", "peak": "Pico en", "peak_at": "Pico a las", "verdict": "Veredicto", "hours": "h", "rising": "creciendo", "ready": "lista para hornear", "past_peak": "pasó el pico, alimenta de nuevo", "sluggish": "lenta, mantenla templada", "feed_starter": "alimentar la masa madre", "mix": "mezclar la masa", "shape": "formar, iniciar fermentación final", "bake": "hornear", "try": "Planifica la alimentación", "tryhint": "Pega JSON como el ejemplo (starter_g, ratio_flour, ratio_water, temp_c, feed_at, bake_at, observed_rise_pct, hours_since_feed) y planifica localmente.", "run": "Construir plan", "ok": "Plan actualizado.", "err": "JSON o datos de alimentación no válidos.", "limits": "Límites honestos: el modelo de crecimiento es regla práctica (unas 2x más lento por cada 10 °C más frío). Tu masa madre, harina y cocina difieren — confía en las marcas del frasco, el olor y la prueba de flotación más que en cualquier reloj."}};
let lang=localStorage.getItem("ara1907-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||"");
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function el(id){return document.getElementById(id);}
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function render(){const d=data,t=I18N[lang];
el("k-flour").textContent=d.flour_g+"g"; el("k-water").textContent=d.water_g+"g";
 el("k-total").textContent=d.total_g+"g"; el("k-peak").textContent="~"+d.peak_hours+t.hours+" · "+d.peak_at;
 el("k-verdict").textContent=t[d.verdict]||d.verdict;
 const last=d.curve[d.curve.length-1];
 el("fill").style.height=Math.min(88,20+last.rise_pct/3)+"%";
 el("curve").innerHTML=d.curve.map(c=>'<div class="bar" title="+'+c.hours+'h '+c.rise_pct+'%" style="height:'+Math.max(4,c.rise_pct/2.4)+'%"></div>').join("");
 const stepKey=s=>s.startsWith("feed")?"feed_starter":s.startsWith("mix")?"mix":s.startsWith("shape")?"shape":"bake";
 el("sched").innerHTML=d.schedule.map(s=>'<div class="row best"><strong>'+esc(s.clock)+'</strong><span>'+esc(t[stepKey(s.step)]||s.step)+"</span></div>").join("");
}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1907-lang",lang);apply();});
el("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:el("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
el("input").value=JSON.stringify({"starter_g": 50, "ratio_flour": 2, "ratio_water": 2, "temp_c": 24, "feed_at": "08:00", "bake_at": "18:00", "observed_rise_pct": 180, "hours_since_feed": 5},null,2);
apply();
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1907 Sourdough Starter Tracker at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1907\",\"porta\":{}}}", PORT)),
            ("GET", "/api/demo") => {
                let p = build_plan(&demo_request()).expect("demo");
                respond(&mut stream, 200, "application/json", &plan_json(&p).to_json())
            }
            ("POST", "/api/plan") => match json::parse(body).and_then(|v| build_plan(&v)) {
                Ok(p) => respond(&mut stream, 200, "application/json", &plan_json(&p).to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
