//! Interface-objeto: calendário de parede destacável (folhinha) — folha
//! grande do dia pendurada por espiral, picote para destacar e pilha de
//! folhas já arrancadas ao lado. Papel creme, faixa vermelha de folhinha
//! antiga, pauta escrita à mão; nada de painel genérico.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 663 — Calendário Editorial Automático</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#2b2620;min-height:100vh;
background:repeating-linear-gradient(90deg,#e7dcc3 0 64px,#e0d2b2 64px 66px)}
header{text-align:center;padding:18px 10px 2px}
h1{margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#6f6350;margin:4px 0 0;font-style:italic}
.parede{max-width:1080px;margin:14px auto;padding:0 14px 30px;
display:grid;grid-template-columns:minmax(320px,520px) 1fr;gap:26px;align-items:start}
@media(max-width:820px){.parede{grid-template-columns:1fr}}
/* ---- a folhinha ---- */
.prego{width:16px;height:16px;border-radius:50%;margin:0 auto -8px;position:relative;z-index:3;
background:radial-gradient(circle at 35% 30%,#f2d492,#8a6a2f 70%);box-shadow:0 2px 3px #0006}
.folha{position:relative;background:#fffdf2;border:1px solid #d8c9a3;
box-shadow:0 14px 24px #5a4a2a44,0 2px 0 #efe3c2;transform-origin:50% -10px}
.folha.destacando{animation:arranca .55s ease-in forwards}
@keyframes arranca{30%{transform:rotate(2.5deg)}100%{transform:rotate(9deg) translate(46px,120px);opacity:0}}
.espiral{display:flex;justify-content:space-evenly;padding:6px 14px 0}
.espiral i{width:14px;height:22px;border:3px solid #7d7466;border-top:none;border-radius:0 0 9px 9px;display:block}
.faixa{background:#a63a2e;color:#fdf3df;text-align:center;padding:7px 6px 5px;margin-top:4px;
letter-spacing:3px;text-transform:uppercase;font-size:15px}
.faixa small{display:block;letter-spacing:5px;font-size:11px;opacity:.85}
.diazao{text-align:center;font-size:150px;line-height:1;font-weight:bold;color:#26221c;padding:6px 0 0}
.semana{text-align:center;font-size:24px;color:#274b73;text-transform:capitalize;margin-top:-8px}
.mesano{text-align:center;color:#6f6350;letter-spacing:2px;text-transform:uppercase;font-size:13px;padding-bottom:8px}
.picote{border-top:3px dashed #c4b28a;margin:4px 14px;position:relative}
.picote span{position:absolute;right:2px;top:-11px;background:#fffdf2;padding:0 4px;color:#a63a2e;font-size:15px}
.pautas{padding:10px 26px 20px;min-height:150px}
.pautas h2{font-size:14px;letter-spacing:2px;text-transform:uppercase;color:#6f6350;margin:4px 0 8px}
.pauta{font-family:'Segoe Print','Bradley Hand','Comic Sans MS',cursive;font-size:17px;
padding:6px 2px;border-bottom:1px dotted #cbb98f;display:flex;gap:10px;align-items:baseline}
.pauta .hora{font-family:Georgia,serif;font-size:13px;color:#a63a2e;white-space:nowrap}
.pauta .canal{margin-left:auto;font-family:Georgia,serif;font-size:11px;letter-spacing:1px;
text-transform:uppercase;border:1.5px solid currentColor;border-radius:3px;padding:1px 6px;transform:rotate(-2deg)}
.pauta.sugerida{opacity:.75}.pauta.sugerida .titulo{text-decoration:underline dashed #2e7d6b}
.vazio{font-style:italic;color:#97876a;padding:14px 0}
.controles{display:flex;gap:10px;justify-content:center;margin-top:16px;flex-wrap:wrap}
button{font:inherit;cursor:pointer;background:#fffdf2;border:2px solid #8a7a55;border-radius:4px;
padding:8px 16px;box-shadow:2px 2px 0 #8a7a5566}
button:hover{background:#f6efdd}
button.destacar{background:#a63a2e;border-color:#7c2a20;color:#fdf3df;font-weight:bold}
/* ---- pilha de folhas destacadas + recados ---- */
.coluna{display:grid;gap:20px}
.pilha{position:relative;min-height:190px}
.pilha h2,.recado h2{font-size:14px;letter-spacing:2px;text-transform:uppercase;color:#6f6350;margin:0 0 10px}
.destacada{position:absolute;width:120px;height:150px;background:#f3ead2;border:1px solid #d8c9a3;
box-shadow:0 6px 12px #5a4a2a33;text-align:center;padding-top:16px;
clip-path:polygon(0 4%,8% 0,20% 3%,34% 0,48% 4%,62% 0,76% 3%,90% 0,100% 4%,100% 100%,0 100%)}
.destacada b{display:block;font-size:52px;color:#8d7c5c}
.destacada small{color:#97876a;text-transform:uppercase;letter-spacing:1px}
.recado{background:#fff8d9;border:1px solid #e3d29a;box-shadow:0 8px 16px #5a4a2a30;
padding:16px 18px;transform:rotate(-.6deg);position:relative}
.recado:before{content:"";position:absolute;top:-9px;left:50%;width:15px;height:15px;border-radius:50%;
background:radial-gradient(circle at 35% 30%,#e88,#a63a2e 70%);box-shadow:0 2px 3px #0006}
.recado ul{margin:6px 0;padding-left:20px}
.recado li{margin:5px 0}
.conflito{color:#a63a2e}
.carimbos{display:flex;gap:10px;flex-wrap:wrap}
.carimbo{border:2px solid currentColor;border-radius:4px;padding:5px 10px;transform:rotate(-1.5deg);
text-transform:uppercase;letter-spacing:1px;font-size:13px;background:#fffdf2aa;cursor:pointer}
.carimbo.ativo{background:#2b2620;color:#fdf3df!important}
textarea{width:100%;font-family:ui-monospace,monospace;font-size:12px;border:1.5px solid #cbb98f;
background:#fffdf2;padding:9px;min-height:110px}
.nota{font-size:13px;color:#6f6350;font-style:italic}
pre{white-space:pre-wrap;font-size:12px;background:#fffdf2;border:1px dashed #cbb98f;padding:10px;max-height:260px;overflow:auto}
</style></head><body>
<header><h1>Calendário Editorial Automático</h1>
<p class="sub">ARA 663 · a folhinha da parede que sabe a cadência de cada canal — 127.0.0.1:6630, nada sai da máquina</p></header>

<div class="parede">
  <section aria-label="Folha do dia">
    <div class="prego"></div>
    <div class="folha" id="folha">
      <div class="espiral" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i></div>
      <div class="faixa"><small>calendário editorial</small><span id="faixa-canal">todos os canais</span></div>
      <div class="diazao" id="diazao">–</div>
      <div class="semana" id="semana">carregando…</div>
      <div class="mesano" id="mesano"></div>
      <div class="picote"><span>✂</span></div>
      <div class="pautas"><h2>Pautas escritas nesta folha</h2><div id="lista-pautas"></div></div>
    </div>
    <div class="controles">
      <button id="anterior" type="button">← folha anterior</button>
      <button id="destacar" class="destacar" type="button">✂ destacar e avançar</button>
      <button id="proximo" type="button">próxima folha →</button>
    </div>
    <p class="nota" id="resumo" style="text-align:center"></p>
  </section>

  <div class="coluna">
    <section class="pilha" aria-label="Folhas já destacadas">
      <h2>Folhas destacadas</h2><div id="pilha"></div>
    </section>
    <section class="recado" aria-label="Cadência por canal">
      <h2>Carimbos de cadência (clique filtra a folha)</h2>
      <div class="carimbos" id="carimbos"></div>
    </section>
    <section class="recado" aria-label="Conflitos e lacunas">
      <h2>Recado preso com alfinete</h2>
      <ul id="recados"></ul>
    </section>
    <section class="recado" aria-label="Planejar seu calendário">
      <h2>Colar seu calendário (JSON)</h2>
      <textarea id="entrada" spellcheck="false" placeholder='{"referencia":"2026-01-05","horizonte_dias":14,"canais":[...],"pautas":[...]}'></textarea>
      <p><button id="planejar" type="button">planejar na folhinha</button></p>
      <pre id="saida" hidden></pre>
    </section>
  </div>
</div>

<script>
const CORES={blog:"#b5533c",instagram:"#c96f2e",newsletter:"#2e7d6b",youtube:"#3a6ea5"};
let plano=null, indice=0, filtro=null, destacadas=[];
const MESES=["janeiro","fevereiro","março","abril","maio","junho","julho","agosto","setembro","outubro","novembro","dezembro"];
const SEMANA=["segunda-feira","terça-feira","quarta-feira","quinta-feira","sexta-feira","sábado","domingo"];
function somar(iso,n){const[a,m,d]=iso.split("-").map(Number);const t=new Date(Date.UTC(a,m-1,d+n));
  return t.toISOString().slice(0,10)}
function diaSemana(iso){const[a,m,d]=iso.split("-").map(Number);
  return SEMANA[(new Date(Date.UTC(a,m-1,d)).getUTCDay()+6)%7]}
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]))}
function dias(){return Array.from({length:plano.horizonte_dias},(_,i)=>somar(plano.referencia,i))}
function render(){
  const data=dias()[indice], [ano,mes,dia]=data.split("-").map(Number);
  document.getElementById("diazao").textContent=dia;
  document.getElementById("semana").textContent=diaSemana(data);
  document.getElementById("mesano").textContent=MESES[mes-1]+" de "+ano+" · folha "+(indice+1)+" de "+plano.horizonte_dias;
  document.getElementById("faixa-canal").textContent=filtro||"todos os canais";
  const doDia=[];
  for(const p of plano.pautas) if(p.data===data&&(!filtro||p.canal===filtro))
    doDia.push({hora:p.hora,titulo:p.titulo,canal:p.canal,sugerida:false});
  for(const s of plano.sugestoes) if(s.data_sugerida===data&&(!filtro||s.canal===filtro))
    doDia.push({hora:s.hora,titulo:s.titulo+" (encaixe sugerido)",canal:s.canal,sugerida:true});
  doDia.sort((a,b)=>a.hora.localeCompare(b.hora));
  document.getElementById("lista-pautas").innerHTML=doDia.length?doDia.map(p=>
    `<div class="pauta${p.sugerida?" sugerida":""}"><span class="hora">${p.hora}</span>`+
    `<span class="titulo">${esc(p.titulo)}</span>`+
    `<span class="canal" style="color:${CORES[p.canal]||"#555"}">${esc(p.canal)}</span></div>`).join("")
    :`<p class="vazio">Folha em branco — nenhum canal tem pauta neste dia. É uma lacuna, ou um respiro?</p>`;
  document.getElementById("resumo").textContent=
    `${plano.total_pautas} pautas · ${plano.agendadas} agendadas · ${plano.sem_data} sem data · `+
    `${plano.total_conflitos} conflito(s) · ${plano.lacunas.length} semana(s) abaixo da meta`;
  document.getElementById("carimbos").innerHTML=plano.canais.map(c=>
    `<span class="carimbo${filtro===c.nome?" ativo":""}" data-canal="${esc(c.nome)}" `+
    `style="color:${CORES[c.nome]||"#555"}">${esc(c.nome)} ${c.cadencia_semana}×/sem · ${c.horario}</span>`).join("");
  for(const el of document.querySelectorAll(".carimbo")) el.onclick=()=>{
    filtro=(filtro===el.dataset.canal)?null:el.dataset.canal;render()};
  const rec=[];
  for(const c of plano.conflitos)
    rec.push(`<li class="conflito">⚠ conflito em <b>${esc(c.canal)}</b> ${c.data} (${c.tipo}): ${esc(c.detalhe)}</li>`);
  for(const l of plano.lacunas)
    rec.push(`<li>lacuna: <b>${esc(l.canal)}</b> semana ${l.semana} (${l.inicio} a ${l.fim}) tem ${l.agendadas} de ${l.meta} — faltam ${l.faltam}</li>`);
  for(const s of plano.sugestoes)
    rec.push(s.data_sugerida
      ?`<li>encaixe: “${esc(s.titulo)}” (${esc(s.canal)}) → <b>${s.data_sugerida}</b> ${s.hora} — ${esc(s.motivo)}</li>`
      :`<li>sem encaixe: “${esc(s.titulo)}” (${esc(s.canal)}) — ${esc(s.motivo)}</li>`);
  document.getElementById("recados").innerHTML=rec.join("")||"<li>Sem conflitos nem lacunas. Parede em ordem.</li>";
  document.getElementById("pilha").innerHTML=destacadas.map((d,i)=>{
    const[,,dia]=d.split("-").map(Number);
    return `<div class="destacada" style="left:${(i%5)*86}px;top:${34+Math.floor(i/5)*26}px;transform:rotate(${(i%3-1)*5}deg)"><b>${dia}</b><small>${diaSemana(d).split("-")[0]}</small></div>`}).join("")
    ||`<p class="nota">Nenhuma ainda — destaque a folha do dia e ela cai aqui.</p>`;
}
function ir(n){indice=Math.min(Math.max(indice+n,0),plano.horizonte_dias-1);render()}
document.getElementById("anterior").onclick=()=>ir(-1);
document.getElementById("proximo").onclick=()=>ir(1);
document.getElementById("destacar").onclick=()=>{
  const folha=document.getElementById("folha");
  if(indice>=plano.horizonte_dias-1){ir(0);return}
  destacadas.push(dias()[indice]);
  folha.classList.add("destacando");
  setTimeout(()=>{folha.classList.remove("destacando");ir(1)},560);
};
document.getElementById("planejar").onclick=async()=>{
  const saida=document.getElementById("saida");saida.hidden=false;
  try{
    const r=await fetch("/api/planejar",{method:"POST",headers:{"Content-Type":"application/json"},
      body:document.getElementById("entrada").value});
    const dados=await r.json();
    if(!r.ok)throw new Error(dados.erro||r.status);
    plano=dados;indice=0;destacadas=[];filtro=null;render();
    saida.textContent=JSON.stringify(dados,null,2);
  }catch(e){saida.textContent="erro: "+e.message}
};
fetch("/api/demo").then(r=>r.json()).then(d=>{plano=d;render()});
</script></body></html>
"##;
