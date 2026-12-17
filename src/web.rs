//! Trilingual page for ARA 1055 (EN default, PT, ES): dark sorting plant.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1055 — Recycling Monitor</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#14532d,transparent),radial-gradient(800px 500px at 110% 110%,#052e16,transparent),#050f08;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d1fae5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#3ddc84,#22c55e);color:#052e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a7d7b8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
.kpi{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(61,220,132,.35)}
.kpi small{color:#86efac;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.kpi b{font-size:clamp(34px,5vw,48px);display:block;margin-top:6px;color:#fff}
.belt{border-radius:22px;padding:18px 16px;background:repeating-linear-gradient(90deg,rgba(255,255,255,.05) 0 46px,rgba(0,0,0,.28) 46px 58px),#0a1f12;border:1px solid rgba(61,220,132,.3)}
.lane{display:grid;grid-template-columns:minmax(110px,150px) 1fr minmax(120px,auto);gap:14px;align-items:center;padding:14px 10px;border-radius:16px;cursor:pointer;border:1px solid transparent}
.lane.sel{border-color:#3ddc84;background:rgba(61,220,132,.08)}
.chip{display:inline-block;border-radius:999px;padding:6px 12px;font-weight:800;color:#052e16}
.bar{position:relative;height:34px;border-radius:99px;background:rgba(255,255,255,.13);overflow:visible}
.bar i{display:block;height:100%;border-radius:99px}
.tick{position:absolute;top:-7px;width:4px;height:48px;background:#3ddc84;border-radius:2px;box-shadow:0 0 12px #3ddc84}
.lane .num{font-size:clamp(22px,3.4vw,34px);font-weight:800;text-align:right}
.lane .meta{color:#a7d7b8;font-size:13px;text-align:right}
.alert{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(250,204,21,.1);border:1px solid rgba(250,204,21,.4);margin-top:10px}
.alert.high{background:rgba(239,68,68,.12);border-color:rgba(239,68,68,.5)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#07130b;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#3ddc84,#22c55e);color:#052e16;cursor:pointer;margin-top:12px}
.note{color:#93c5a5;font-size:14px;line-height:1.55;margin-top:16px}
@media(max-width:640px){.lane{grid-template-columns:1fr}.lane .num,.lane .meta{text-align:left}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1055</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="summary"></h2><div class="kpis" id="kpis"></div></section>
<section class="card"><h2 data-i18n="flow"></h2><div class="belt" id="lanes"></div>
<h3><span data-i18n="detail"></span> — <span id="selname">–</span></h3><p id="detail" class="note"></p></section>
<section class="card"><h2 data-i18n="alerts"></h2><div id="alerts"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Recycling Monitor",subtitle:"A dark sorting-plant console for recycling indicators: rate per material against its target, contamination and alerts — private and offline.",flow:"Flow by material on the sorting line",alerts:"Alerts",summary:"Plant summary",detail:"Selected material",try:"Monitor your materials",tryhint:"Paste JSON like the example with materials, collected and recycled kilograms, target rate and contamination, then analyze locally.",analyze:"Analyze",limits:"Honest limits: a local indicator organizer based on numbers you provide. It does not replace the official environmental agency or your waste manager, and it is not an official recycling report.",paper:"Paper",plastic:"Plastic",glass:"Glass",metal:"Metal",rate:"recycling rate",target:"target",contamination:"contamination",collected:"collected",recycled:"recycled",on_target:"on target",near:"near target",below:"below target",overall_rate:"Overall rate",total_collected:"Collected",total_recycled:"Recycled",weighted_contamination:"Weighted contamination",materials_on_target:"Materials on target",worst_gap:"Largest gap",no_alerts:"No alerts. The line is running clean.",below_target:"Rate below target",high_contamination:"High contamination",moderate_contamination:"Moderate contamination",audit_loads:"Audit incoming loads and reject contaminated batches",sorting_training:"Train sorting crews and label bins clearly",collection_campaign:"Run a collection campaign for this material",keep_pace:"Keep the current pace and routine checks",recommendation:"Recommendation",gap:"gap",ok:"Indicators updated.",err:"Invalid JSON or numbers."},
pt:{title:"Monitor de Reciclagem",subtitle:"Console escuro de planta de triagem para indicadores de reciclagem: taxa por material contra a meta, contaminação e alertas — privado e offline.",flow:"Fluxo por material na linha de triagem",alerts:"Alertas",summary:"Resumo da planta",detail:"Material selecionado",try:"Monitore seus materiais",tryhint:"Cole JSON como o exemplo com materiais, quilos coletados e reciclados, meta e contaminação, e analise localmente.",analyze:"Analisar",limits:"Limites honestos: organizador local de indicadores a partir de números que você fornece. Não substitui o órgão ambiental oficial nem o gestor de resíduos, e não é um relatório oficial de reciclagem.",paper:"Papel",plastic:"Plástico",glass:"Vidro",metal:"Metal",rate:"taxa de reciclagem",target:"meta",contamination:"contaminação",collected:"coletado",recycled:"reciclado",on_target:"na meta",near:"perto da meta",below:"abaixo da meta",overall_rate:"Taxa geral",total_collected:"Coletado",total_recycled:"Reciclado",weighted_contamination:"Contaminação ponderada",materials_on_target:"Materiais na meta",worst_gap:"Maior lacuna",no_alerts:"Sem alertas. A linha está rodando limpa.",below_target:"Taxa abaixo da meta",high_contamination:"Contaminação alta",moderate_contamination:"Contaminação moderada",audit_loads:"Auditar cargas recebidas e rejeitar lotes contaminados",sorting_training:"Treinar equipes de triagem e rotular lixeiras com clareza",collection_campaign:"Fazer campanha de coleta para este material",keep_pace:"Manter o ritmo atual e as checagens de rotina",recommendation:"Recomendação",gap:"lacuna",ok:"Indicadores atualizados.",err:"JSON ou números inválidos."},
es:{title:"Monitor de Reciclaje",subtitle:"Consola oscura de planta de clasificación para indicadores de reciclaje: tasa por material contra su meta, contaminación y alertas — privado y sin conexión.",flow:"Flujo por material en la línea de clasificación",alerts:"Alertas",summary:"Resumen de la planta",detail:"Material seleccionado",try:"Monitorea tus materiales",tryhint:"Pega JSON como el ejemplo con materiales, kilos recogidos y reciclados, meta y contaminación, y analiza localmente.",analyze:"Analizar",limits:"Límites honestos: organizador local de indicadores a partir de números que aportas. No sustituye al organismo ambiental oficial ni a tu gestor de residuos, y no es un informe oficial de reciclaje.",paper:"Papel",plastic:"Plástico",glass:"Vidrio",metal:"Metal",rate:"tasa de reciclaje",target:"meta",contamination:"contaminación",collected:"recogido",recycled:"reciclado",on_target:"en la meta",near:"cerca de la meta",below:"bajo la meta",overall_rate:"Tasa general",total_collected:"Recogido",total_recycled:"Reciclado",weighted_contamination:"Contaminación ponderada",materials_on_target:"Materiales en la meta",worst_gap:"Mayor brecha",no_alerts:"Sin alertas. La línea funciona limpia.",below_target:"Tasa bajo la meta",high_contamination:"Contaminación alta",moderate_contamination:"Contaminación moderada",audit_loads:"Auditar cargas recibidas y rechazar lotes contaminados",sorting_training:"Capacitar equipos de clasificación y etiquetar contenedores con claridad",collection_campaign:"Hacer una campaña de recogida para este material",keep_pace:"Mantener el ritmo actual y los controles de rutina",recommendation:"Recomendación",gap:"brecha",ok:"Indicadores actualizados.",err:"JSON o números no válidos."}};
let lang=localStorage.getItem("ara1055-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel="plastic";
const COLORS={paper:"#38bdf8",plastic:"#facc15",glass:"#2dd4bf",metal:"#a78bfa"};
const ORDER=["paper","plastic","glass","metal"];
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 const kpis=[[t.overall_rate,data.overall_rate.toFixed(2)+"%"],[t.total_collected,data.total_collected_kg.toLocaleString()+" kg"],
  [t.weighted_contamination,data.weighted_contamination.toFixed(2)+"%"],[t.materials_on_target,data.on_target+" / "+data.count],
  [t.worst_gap,t[data.worst_gap_material]],[t.alerts,String(data.alert_count)]];
 document.getElementById("kpis").innerHTML=kpis.map(k=>'<div class="kpi"><small>'+k[0]+'</small><b>'+k[1]+'</b></div>').join("");
 const rows=[...data.materials].sort((a,b)=>ORDER.indexOf(a.material)-ORDER.indexOf(b.material));
 document.getElementById("lanes").innerHTML=rows.map(r=>
  '<div class="lane'+(r.material===sel?" sel":"")+'" data-m="'+r.material+'"><div><span class="chip" style="background:'+COLORS[r.material]+'">'+t[r.material]+'</span><div class="meta" style="text-align:left;margin-top:8px">'+t[r.status]+' · '+t.gap+' '+(r.gap>0?"+":"")+r.gap.toFixed(1)+'</div></div>'+
  '<div class="bar"><i style="width:'+Math.min(100,r.rate)+'%;background:'+COLORS[r.material]+'"></i><span class="tick" style="left:'+Math.min(100,r.target_rate)+'%"></span></div>'+
  '<div><div class="num">'+r.rate.toFixed(1)+'%</div><div class="meta">'+t.target+' '+r.target_rate+'% · '+t.contamination+' '+r.contamination+'%</div></div></div>').join("");
 document.querySelectorAll("[data-m]").forEach(e=>e.onclick=()=>{sel=e.dataset.m;render();});
 const s=data.materials.find(r=>r.material===sel)||data.materials[0];
 document.getElementById("selname").textContent=t[s.material];
 document.getElementById("detail").textContent=t.collected+" "+s.collected_kg.toLocaleString()+" kg · "+t.recycled+" "+s.recycled_kg.toLocaleString()+" kg · "+t.rate+" "+s.rate.toFixed(2)+"% · "+t.recommendation+": "+t[s.recommendation]+".";
 const alerts=data.materials.flatMap(r=>r.alerts.map(a=>({m:r.material,a:a})));
 document.getElementById("alerts").innerHTML=alerts.length?alerts.map(x=>'<div class="alert'+(x.a==="high_contamination"?" high":"")+'"><strong>'+t[x.m]+'</strong><span>'+t[x.a]+'</span></div>').join(""):'<p class="note">'+t.no_alerts+'</p>';}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1055-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/monitor",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); if(!data.materials.some(m=>m.material===sel))sel=data.materials[0].material; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({materials:[{material:"paper",collected_kg:4200,recycled_kg:3360,target_rate:75,contamination:6},{material:"plastic",collected_kg:2800,recycled_kg:1540,target_rate:65,contamination:14}]},null,2);
apply();
</script></body></html>
"##;
