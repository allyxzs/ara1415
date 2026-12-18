pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Lunar Landing Atlas</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:#0a0a0f;color:#f4f4f5;min-height:100vh}
.wrap{max-width:1080px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}.badge{background:#d6d3d1;color:#111;font-weight:800;border-radius:999px;padding:6px 14px}
h1{font-size:clamp(28px,5vw,46px);margin:0;letter-spacing:-.02em}.sub{color:#d4d4d8;max-width:640px;line-height:1.5}
.langs{display:flex;gap:6px;align-items:center;flex-wrap:wrap}.langs button{background:rgba(255,255,255,.07);color:#e4e4e7;border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:7px 14px;cursor:pointer;font-weight:700}
.langs button.on{background:#d6d3d1;color:#111;border-color:#d6d3d1}
.hero{margin:22px 0;border:1px solid rgba(255,255,255,.12);border-radius:26px;background:linear-gradient(145deg,rgba(255,255,255,.09),rgba(255,255,255,.02));backdrop-filter:blur(10px);padding:22px;overflow:hidden;position:relative}
.herocap{color:#e4e4e7;margin-top:14px;font-size:14px}
.calgrid{display:grid;grid-template-columns:repeat(7,minmax(34px,1fr));gap:8px}.sol{aspect-ratio:1.4;display:grid;place-items:center;border-radius:12px;background:rgba(239,68,68,.12);border:1px solid rgba(239,68,68,.35);font-weight:700}.sol.hot{background:linear-gradient(145deg,#ef4444,#f97316);color:#1c0a00}
.moonwrap{display:grid;place-items:center}.moon{position:relative;width:min(380px,82vw);aspect-ratio:1;border-radius:50%;background:radial-gradient(circle at 36% 32%,#fafaf9,#d6d3d1 45%,#78716c 82%,#44403c);box-shadow:0 0 70px rgba(214,211,209,.35)}
.pin{position:absolute;width:13px;height:13px;border-radius:50%;background:#111;border:3px solid #fbbf24;transform:translate(-50%,-50%)}
.ring{position:absolute;width:17px;height:17px;border-radius:50%;border:3px dashed #111;transform:translate(-50%,-50%)}
.rib svg,.curt svg{width:100%;height:220px;display:block}.curt{background:linear-gradient(180deg,#04140d,#0a0a0f)}
.star{position:absolute;width:3px;height:3px;border-radius:50%;background:#fff;opacity:.85}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:16px}
.card{border:1px solid rgba(255,255,255,.12);border-radius:22px;background:rgba(255,255,255,.05);backdrop-filter:blur(10px);padding:20px}
.fld{display:block;margin:0 0 12px}.fld span{display:block;color:#d4d4d8;font-size:13px;margin-bottom:5px}
input{width:100%;background:rgba(0,0,0,.4);color:#fff;border:1px solid rgba(255,255,255,.2);border-radius:12px;padding:11px 12px;font-size:16px}
.btns{display:flex;gap:10px;flex-wrap:wrap;margin-top:6px}
button.act{background:linear-gradient(120deg,#d6d3d1,#a8a29e);color:#111;border:0;border-radius:999px;padding:12px 20px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f4f4f5;border:1px solid rgba(255,255,255,.3);border-radius:999px;padding:12px 20px;font-weight:700;cursor:pointer}
.big{font-size:clamp(38px,7vw,64px);font-weight:900;color:#d6d3d1;line-height:1;word-break:break-word}
pre{white-space:pre-wrap;word-break:break-word;background:rgba(0,0,0,.45);border-radius:14px;padding:14px;max-height:380px;overflow:auto;font-size:13px}
.note,.foot{color:#a1a1aa;font-size:13px;line-height:1.5}code{color:#d6d3d1}
</style></head><body><main class="wrap">
<header><div class="brand"><span class="badge">ARA 1415</span><h1 data-i18n="title"></h1></div>
<nav class="langs" aria-label="Language"><span data-i18n="lang"></span>
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<p class="sub" data-i18n="subtitle"></p>
<div class="hero moonwrap"><div class="moon"><span class="pin" style="left:58%;top:42%"></span><span class="pin" style="left:52%;top:55%"></span><span class="pin" style="left:46%;top:48%"></span><span class="pin" style="left:63%;top:36%"></span><span class="pin" style="left:55%;top:30%"></span><span class="pin" style="left:40%;top:60%"></span><span class="pin" style="left:70%;top:52%"></span><span class="pin" style="left:34%;top:44%"></span><span class="pin" style="left:48%;top:68%"></span><span class="pin" style="left:66%;top:64%"></span><span class="ring" style="left:22%;top:26%"></span></div><div class="herocap" data-i18n="hero_caption"></div></div>
<section class="grid"><div class="card"><label class="fld"><span data-i18n="f0"></span><input data-json="lat" data-type="number" value="0.67"></label><label class="fld"><span data-i18n="f1"></span><input data-json="lon" data-type="number" value="23.47"></label><label class="fld"><span data-i18n="f2"></span><input data-json="kind" data-type="text" value="all"></label>
<div class="btns"><button class="act" id="calc" data-i18n="run"></button><button class="ghost" id="demo" data-i18n="demo"></button></div>
<p class="note" data-i18n="note"></p><p class="note"><span data-i18n="api"></span>: <code>GET /api/health</code> · <code>GET /api/demo</code> · <code>POST /api/atlas</code></p></div>
<div class="card"><div class="big" id="big">—</div><p data-i18n="headline_label"></p>
<h2 data-i18n="result"></h2><p class="note" id="status" data-i18n="ready"></p><pre id="out">{}</pre></div></section>
<p class="foot" data-i18n="footer"></p></main><script>
const I18N={
en: {
"title": "Lunar Landing Atlas",
"subtitle": "Every crewed and robotic touchdown on the Moon, pinned on one quiet map.",
"hero_caption": "Near side pins · far side marked with a ring",
"headline_label": "km to nearest site",
"demo": "Run offline demo",
"run": "Calculate",
"result": "Result",
"ready": "Ready — everything runs on this machine.",
"done": "Done.",
"note": "Local-first: no account, no telemetry, no external network.",
"footer": "ARA family · local & private",
"lang": "Language",
"api": "JSON API",
"f0": "Latitude (°)",
"f1": "Longitude (°)",
"f2": "Kind: all / crewed / robotic",
},
pt: {
"title": "Lunar Landing Atlas",
"subtitle": "Cada pouso tripulado e robótico na Lua, marcado num único mapa silencioso.",
"hero_caption": "Marcadores do lado visível · lado oculto com anel",
"headline_label": "km até o local mais próximo",
"demo": "Rodar demo offline",
"run": "Calcular",
"result": "Resultado",
"ready": "Pronto — tudo roda nesta máquina.",
"done": "Feito.",
"note": "Local-first: sem conta, sem telemetria, sem rede externa.",
"footer": "Família ARA · local e privado",
"lang": "Idioma",
"api": "API JSON",
"f0": "Latitude (°)",
"f1": "Longitude (°)",
"f2": "Tipo: all / crewed / robotic",
},
es: {
"title": "Lunar Landing Atlas",
"subtitle": "Cada aterrizaje tripulado y robótico en la Luna, marcado en un solo mapa silencioso.",
"hero_caption": "Marcadores del lado visible · lado oculto con anillo",
"headline_label": "km al sitio más cercano",
"demo": "Ejecutar demo sin conexión",
"run": "Calcular",
"result": "Resultado",
"ready": "Listo: todo funciona en esta máquina.",
"done": "Hecho.",
"note": "Local-first: sin cuenta, sin telemetría, sin red externa.",
"footer": "Familia ARA · local y privado",
"lang": "Idioma",
"api": "API JSON",
"f0": "Latitud (°)",
"f1": "Longitud (°)",
"f2": "Tipo: all / crewed / robotic",
},
};
let lang=localStorage.getItem('ara1415-lang')||'en'; if(!I18N[lang])lang='en';
function apply(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 document.querySelectorAll('[data-i18n]').forEach(el=>{el.textContent=I18N[lang][el.dataset.i18n]||'';});
 document.querySelectorAll('.langs button').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
 document.title=I18N[lang].title;}
document.querySelectorAll('.langs button').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara1415-lang',lang);apply();});
function show(data){document.getElementById('out').textContent=JSON.stringify(data,null,2);
 const v=data['nearest_km']; document.getElementById('big').textContent=(v===undefined?'—':v);
 document.getElementById('status').textContent=I18N[lang].done;}
async function runDemo(){const r=await fetch('/api/demo');show(await r.json());}
async function runCalc(){const body={};
 document.querySelectorAll('input[data-json]').forEach(i=>{body[i.dataset.json]=i.dataset.type==='number'?parseFloat(i.value):i.value;});
 const r=await fetch('/api/atlas',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
 show(await r.json());}
document.getElementById('demo').onclick=runDemo;document.getElementById('calc').onclick=runCalc;apply();
</script></body></html>
"####;
