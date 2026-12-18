pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1459 — Space Weather Alerts</title><style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f8717133,transparent),#070b12;color:#eef4ff}
main{max-width:1180px;margin:auto;padding:28px 20px 48px}header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
h1{font-size:clamp(30px,5vw,54px);margin:4px 0;letter-spacing:-.03em}.sub{color:#a8b6c8;max-width:680px;line-height:1.55}
.pills{display:flex;gap:8px;flex-wrap:wrap}.pills button,.run{border:1px solid #ffffff2a;background:#ffffff12;color:#fff;border-radius:999px;padding:10px 16px;cursor:pointer;font-weight:700}
.pills button.on{background:#f87171;color:#071018;border-color:#f87171}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(320px,100%),1fr));gap:18px;margin-top:22px}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff1f;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0008;min-width:0}
.hero{min-height:300px;display:flex;flex-direction:column;justify-content:space-between;overflow:hidden}.big{font-size:clamp(44px,8vw,84px);font-weight:900;color:#f87171;line-height:1;overflow-wrap:anywhere}
.burst{display:flex;align-items:flex-end;gap:7px;height:170px}.burst i{flex:1;border-radius:99px 99px 6px 6px;box-shadow:0 0 24px #f8717188}
.beacons{display:flex;gap:18px;align-items:center;justify-content:center;height:170px;flex-wrap:wrap}.beacon{width:74px;height:74px;border-radius:50%;background:#22c55e;box-shadow:0 0 44px #22c55e99}.b1{background:#a3e635}.b2{background:#facc15;box-shadow:0 0 44px #facc1599}.b3{background:#fb923c;box-shadow:0 0 44px #fb923c99}.b4{background:#f87171;box-shadow:0 0 54px #f87171}
.mosaic{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;height:190px}.mosaic i{border-radius:14px;border:1px solid #ffffff22}
.layers{display:flex;flex-direction:column;gap:9px;padding:18px 40px 18px 0}.layers i{height:24px;border-radius:8px;opacity:.88;box-shadow:0 8px 24px #0007}
label{display:block;margin:14px 0;color:#c6d3e4;font-size:14px}input{display:block;width:100%;margin-top:7px;padding:13px;border-radius:14px;border:1px solid #ffffff2a;background:#0b1220;color:#fff;font-size:17px}
.run{background:#f87171;color:#071018;border:0;width:100%;margin-top:8px}#result{line-height:1.65;color:#dbe7f5;overflow-wrap:anywhere}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(150px,100%),1fr));gap:12px}.metric{background:#ffffff0d;border:1px solid #ffffff1c;border-radius:18px;padding:16px;min-width:0}
.metric b{display:block;font-size:30px;color:#f87171;overflow-wrap:anywhere}.metric span{color:#9fb0c3;font-size:13px}
.bars{display:flex;align-items:flex-end;gap:8px;height:130px;margin-top:16px}.bars i{flex:1;min-height:6px;border-radius:8px 8px 3px 3px;background:linear-gradient(180deg,#f87171,#ffffff22)}
small,footer{color:#8fa1b7;line-height:1.55}footer{margin-top:22px}
</style></head><body><main>
<header><div><small>ARA 1459 · 127.0.0.1:14590</small><h1>Space Weather Alerts</h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="pills" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="grid">
<div class="card hero"><div><small data-i18n="hero"></small><div class="big" id="heroVal">—</div></div><div class="beacons"><span class="beacon b0"></span><span class="beacon b1"></span><span class="beacon b2"></span><span class="beacon b3"></span><span class="beacon b4"></span></div></div>
<div class="card"><h2 data-i18n="runTitle"></h2><label><span data-i18n="in1"></span><input id="in1" type="number" min="0" max="9" step="0.1" value="6.3"></label><label><span data-i18n="in2"></span><input id="in2" type="number" min="200" max="1000" step="10" value="640"></label><label><span data-i18n="in3"></span><input id="in3" type="number" min="-30" max="20" step="1" value="-14"></label><button class="run" id="run" data-i18n="runBtn"></button><p id="result"></p></div>
<div class="card"><h2 data-i18n="chart"></h2><div class="metrics">
<div class="metric"><b id="m1">—</b><span data-i18n="m1"></span></div><div class="metric"><b id="m2">—</b><span data-i18n="m2"></span></div><div class="metric"><b id="m3">—</b><span data-i18n="m3"></span></div></div>
<div class="bars" id="bars"></div><p><small data-i18n="note"></small></p></div>
</section><footer data-i18n="footer"></footer></main>
<script>
const I18N={"en":{"subtitle":"A local simulator for space-weather alert rules: Kp, solar-wind speed and IMF Bz in, beacon level out. No live feed, no cloud.","hero":"Alert beacon","runTitle":"Simulate conditions","in1":"Kp index (0–9)","in2":"Solar wind speed (km/s)","in3":"IMF Bz (nT, negative is geoeffective)","runBtn":"Evaluate rules","chart":"Demo scenarios (fictional)","m1":"scenarios","m2":"highest score","m3":"orange/red","note":"Thresholds are illustrative teaching rules, not official NOAA G/S/R scales.","footer":"Local-first · 127.0.0.1:14590 · no telemetry · simulator only — official alerts come from NOAA SWPC / ESA.","result":"Score {score}/100 from Kp {kp}, wind {wind} km/s, Bz {bz} nT.","green":"GREEN","yellow":"YELLOW","orange":"ORANGE","red":"RED"},"pt":{"subtitle":"Um simulador local de regras de alerta de clima espacial: índice Kp, velocidade do vento solar e Bz do IMF entram, nível do farol sai. Sem feed ao vivo, sem nuvem.","hero":"Farol de alerta","runTitle":"Simular condições","in1":"Índice Kp (0–9)","in2":"Velocidade do vento solar (km/s)","in3":"Bz do IMF (nT, negativo é geoeefetivo)","runBtn":"Avaliar regras","chart":"Cenários de demonstração (fictícios)","m1":"cenários","m2":"maior pontuação","m3":"laranja/vermelho","note":"Os limiares são regras ilustrativas de ensino, não as escalas oficiais G/S/R da NOAA.","footer":"Local e privado · 127.0.0.1:14590 · sem telemetria · só simulador — alertas oficiais vêm de NOAA SWPC / ESA.","result":"Pontuação {score}/100 a partir de Kp {kp}, vento {wind} km/s, Bz {bz} nT.","green":"VERDE","yellow":"AMARELO","orange":"LARANJA","red":"VERMELHO"},"es":{"subtitle":"Un simulador local de reglas de alerta de clima espacial: índice Kp, velocidad del viento solar y Bz del IMF entran, nivel de la baliza sale. Sin datos en vivo, sin nube.","hero":"Baliza de alerta","runTitle":"Simular condiciones","in1":"Índice Kp (0–9)","in2":"Velocidad del viento solar (km/s)","in3":"Bz del IMF (nT, negativo es geoefectivo)","runBtn":"Evaluar reglas","chart":"Escenarios de demostración (ficticios)","m1":"escenarios","m2":"puntuación máxima","m3":"naranja/rojo","note":"Los umbrales son reglas ilustrativas de enseñanza, no las escalas oficiales G/S/R de NOAA.","footer":"Local y privado · 127.0.0.1:14590 · sin telemetría · solo simulador — las alertas oficiales vienen de NOAA SWPC / ESA.","result":"Puntuación {score}/100 desde Kp {kp}, viento {wind} km/s, Bz {bz} nT.","green":"VERDE","yellow":"AMARILLO","orange":"NARANJA","red":"ROJO"}};let lang=localStorage.getItem("ara1459-lang")||"en";if(!I18N[lang])lang="en";
const $=id=>document.getElementById(id);
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));compute();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1459-lang",lang);apply();});
function vals(){return [1,2,3].map(i=>parseFloat($("in"+i).value)||0);}
function compute(){const t=I18N[lang],[x,y,z]=vals();let score=0;if(x>=7)score+=45;else if(x>=5)score+=32;else if(x>=4)score+=16;if(y>=700)score+=25;else if(y>=550)score+=16;else if(y>=450)score+=8;if(z<=-15)score+=30;else if(z<=-8)score+=20;else if(z<=-4)score+=10;
const level=score>=70?t.red:score>=45?t.orange:score>=20?t.yellow:t.green;$("heroVal").textContent=level;
$("result").textContent=t.result.replace("{score}",score).replace("{kp}",x).replace("{wind}",y).replace("{bz}",z);}
$("run").onclick=async()=>{compute();try{const [x,y,z]=vals();const r=await fetch("/api/evaluate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({a:x,b:y,c:z})});const d=await r.json();$("result").textContent+=" · API: "+JSON.stringify(d);}catch(e){}};
[1,2,3].forEach(i=>$("in"+i).oninput=compute);
fetch("/api/demo").then(r=>r.json()).then(d=>{d.metrics.forEach((v,i)=>$("m"+(i+1)).textContent=v);
const mx=Math.max(...d.items.map(i=>i.value),1);$("bars").innerHTML=d.items.map(i=>`<i title="${i.label}: ${i.value}" style="height:${Math.max(6,i.value/mx*100)}%"></i>`).join("");}).catch(()=>{});
apply();
</script></body></html>"####;
