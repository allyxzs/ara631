//! Interface-objeto: caixa registradora antiga de balcão — corpo de
//! metal escuro e latão, teclas redondas que filtram por meio e bobina
//! de papel térmico saindo pelo topo com os matches impressos.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 631 — Ponte de Pagamentos</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:repeating-linear-gradient(0deg,#e6dcc4 0 54px,#ded0b2 54px 56px);
color:#33302a;min-height:100vh}
header{text-align:center;padding:20px 10px 0}
h1{margin:0;font-size:33px;letter-spacing:2px;text-transform:uppercase;color:#3d2c12}
.sub{font-style:italic;color:#6a5a3d;margin:4px 0 0}
.balcao{max-width:1060px;margin:16px auto 0;padding:0 14px;display:grid;
grid-template-columns:1fr 360px;gap:22px;align-items:start}
@media(max-width:860px){.balcao{grid-template-columns:1fr}}
/* corpo da registradora */
.registradora{background:linear-gradient(#4a4438,#2e2a22 70%);border:5px solid #1c1912;
border-radius:26px 26px 14px 14px;padding:20px 22px 24px;color:#f3e9d2;
box-shadow:0 18px 34px #0007,inset 0 2px 0 #ffffff33}
.marca{text-align:center;letter-spacing:4px;font-variant:small-caps;color:#e8cf9a;
border-bottom:2px solid #b08d4f;padding-bottom:8px;margin-bottom:14px}
.janela{background:#1c1006;border:4px inset #b08d4f;border-radius:8px;
text-align:center;padding:10px;margin-bottom:16px}
.janela .rotulo{font-size:12px;letter-spacing:3px;color:#c9ab7c;text-transform:uppercase}
.janela .valor{font-family:'Courier New',monospace;font-size:34px;color:#ffd98a}
.teclas{display:grid;grid-template-columns:repeat(4,1fr);gap:12px}
.tecla{aspect-ratio:1;border-radius:50%;border:3px solid #1c1912;cursor:pointer;
font-family:Georgia,serif;font-variant:small-caps;font-size:14px;letter-spacing:1px;
background:radial-gradient(circle at 36% 30%,#fff8e6,#d9c9a3 72%);
color:#3d2c12;box-shadow:0 5px 0 #1c1912,0 8px 14px #0008}
.tecla:active{transform:translateY(4px);box-shadow:0 1px 0 #1c1912}
.tecla.ativa{background:radial-gradient(circle at 36% 30%,#ffe9b0,#c9932b 75%)}
.tecla.pix{background:radial-gradient(circle at 36% 30%,#cdeede,#2e7d6b 78%);color:#fff}
.tecla.cartao{background:radial-gradient(circle at 36% 30%,#f3c9bb,#b5533c 78%);color:#fff}
.tecla.boleto{background:radial-gradient(circle at 36% 30%,#f7e3ae,#c9932b 78%);color:#fff}
.gaveta{margin-top:18px;background:linear-gradient(#3a352a,#26221a);
border:3px solid #1c1912;border-radius:8px;padding:12px 16px}
.gaveta .puxador{width:110px;height:16px;margin:0 auto 10px;border:4px solid #b08d4f;
border-top:0;border-radius:0 0 18px 18px}
.resumo{font-size:15px;line-height:1.6;margin:0}
.resumo b{color:#ffd98a}
/* bobina de papel */
.bobina{position:relative}
.rolo{height:34px;margin:0 26px;background:repeating-linear-gradient(90deg,#fffdf4 0 6px,#e8dfca 6px 12px);
border:2px solid #b3a37e;border-radius:17px;box-shadow:inset 0 -8px 12px #0003}
.papel{background:#fffdf4;margin:0 14px;padding:20px 20px 30px;
font-family:'Courier New',monospace;font-size:13px;color:#33302a;
box-shadow:0 14px 26px #0005;
clip-path:polygon(0 0,100% 0,100% calc(100% - 10px),95% 100%,90% calc(100% - 10px),
85% 100%,80% calc(100% - 10px),75% 100%,70% calc(100% - 10px),65% 100%,
60% calc(100% - 10px),55% 100%,50% calc(100% - 10px),45% 100%,40% calc(100% - 10px),
35% 100%,30% calc(100% - 10px),25% 100%,20% calc(100% - 10px),15% 100%,
10% calc(100% - 10px),5% 100%,0 calc(100% - 10px))}
.papel .cab{text-align:center;border-bottom:1px dashed #999;padding-bottom:9px;
margin-bottom:9px;letter-spacing:1px}
.linha{display:flex;justify-content:space-between;gap:8px;padding:3px 0}
.ok{color:#1e6b4f}.div{color:#9c3a2b}.pend{color:#8a6a1d}
.total{border-top:2px solid #33302a;margin-top:10px;padding-top:8px;font-weight:bold;
display:flex;justify-content:space-between}
.carimbo{display:inline-block;border:3px double #9c3a2b;color:#9c3a2b;padding:2px 10px;
transform:rotate(-3deg);font-weight:bold;letter-spacing:2px;margin-top:12px}
main{max-width:1060px;margin:20px auto 0;padding:0 14px 38px}
.ficha{background:#f3e9d2;border:3px solid #8a6a35;border-radius:6px;padding:16px 18px;
box-shadow:6px 6px 0 #8a6a3566}
.ficha h2{margin-top:0;font-variant:small-caps;letter-spacing:1px}
textarea{width:100%;min-height:120px;font-family:'Courier New',monospace;font-size:12px;
border:2px solid #8a6a35;border-radius:4px;background:#fffdf4;padding:8px}
button.acao{background:#3d2c12;color:#f3e9d2;border:2px solid #b08d4f;border-radius:6px;
padding:9px 18px;font:inherit;font-variant:small-caps;letter-spacing:1px;cursor:pointer}
.nota{font-size:13.5px;color:#6a5a3d;font-style:italic}
</style></head><body>
<header><h1>Ponte de Pagamentos</h1>
<p class="sub">ARA 631 · Pix, cartões e boletos reconciliados no balcão —
127.0.0.1:6310, nada sai da máquina</p></header>

<section class="balcao">
<div class="registradora">
 <div class="marca">Registradora ARA · modelo 631</div>
 <div class="janela"><div class="rotulo">líquido do período</div>
 <div class="valor" id="liquido">…</div></div>
 <div class="teclas" role="group" aria-label="Filtrar por meio de pagamento">
  <button class="tecla ativa" data-meio="">todos</button>
  <button class="tecla pix" data-meio="pix">pix</button>
  <button class="tecla cartao" data-meio="cartao">cartão</button>
  <button class="tecla boleto" data-meio="boleto">boleto</button>
  <button class="tecla" data-meio="divergencias">diverg.</button>
  <button class="tecla" data-meio="pendentes">pend.</button>
  <button class="tecla" id="tilintar">tilim!</button>
  <button class="tecla" id="imprimir">imprimir</button>
 </div>
 <div class="gaveta"><div class="puxador"></div>
 <p class="resumo" id="resumo">abrindo a gaveta…</p></div>
</div>

<div class="bobina"><div class="rolo"></div>
 <div class="papel"><div class="cab">*** PONTE DE PAGAMENTOS ***<br>
 <span id="papel-filtro">todos os meios</span></div>
 <div id="papel"></div>
 <div class="total"><span>LÍQUIDO</span><span id="papel-total">…</span></div>
 <span class="carimbo">CONCILIADO</span></div>
</div>
</section>

<main><section class="ficha"><h2>Passar outro lote no caixa</h2>
<p class="nota">Cole pedidos e recebimentos em JSONL (uma linha por item:
<code>tipo</code> pedido/recebimento, <code>id</code>, <code>valor</code>,
<code>data</code>, <code>meio</code>, <code>referencia</code>). A
reconciliação roda aqui mesmo; integração com provedor é só simulada
(comando <code>provedor</code> no terminal, credencial mascarada).
Isto confere recebimentos; não movimenta dinheiro nem substitui
contador ou consultor financeiro.</p>
<textarea id="jsonl" aria-label="Pedidos e recebimentos em JSONL"></textarea>
<p><button class="acao" id="analisar">Reconciliar no caixa</button></p>
<div id="resultado"></div></section></main>

<script>
let dados=null,filtro='';
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const brl=c=>(c<0?'-':'')+'R$ '+(Math.abs(c)/100).toLocaleString('pt-BR',
 {minimumFractionDigits:2,maximumFractionDigits:2});
function desenharPapel(){
 const rotulos={'':'todos os meios',pix:'só pix',cartao:'só cartão',
  boleto:'só boleto',divergencias:'só divergências',pendentes:'só pendentes'};
 document.getElementById('papel-filtro').textContent=rotulos[filtro];
 let linhas='';
 if(filtro==='pendentes'){
  linhas=dados.pedidos_pendentes.map(id=>{
   const p=dados.pedidos.find(x=>x.id===id)||{};
   return '<div class="linha pend"><span>⏳ '+esc(id)+' '+esc(p.cliente||'')+
    '</span><span>'+brl(p.valor_centavos||0)+'</span></div>';}).join('');
 }else{
  linhas=dados.matches.filter(m=>!filtro||filtro==='divergencias'?filtro!== 'divergencias':m.meio===filtro)
   .map(m=>'<div class="linha ok"><span>✓ '+esc(m.pedido)+' ← '+esc(m.recebimento)+
    ' ('+esc(m.meio)+(m.tipo==='valor_data'?', valor+data':'')+')</span><span>'+
    brl(m.liquido_centavos)+'</span></div>').join('');
  if(!filtro||filtro==='divergencias')
   linhas+=dados.lista_divergencias.filter(d=>!filtro||true)
    .map(d=>'<div class="linha div"><span>✗ '+esc(d.recebimento)+
     (d.pedido?' → '+esc(d.pedido):'')+' '+esc(d.motivo)+'</span><span>'+
     brl(d.diferenca_centavos)+'</span></div>').join('');
  if(!filtro)
   linhas+=dados.pedidos_pendentes.map(id=>
    '<div class="linha pend"><span>⏳ '+esc(id)+' pendente</span><span>—</span></div>').join('');
 }
 document.getElementById('papel').innerHTML=linhas||'<p>(nada impresso)</p>';
 const meio=dados.por_meio.find(m=>m.meio===filtro);
 document.getElementById('papel-total').textContent=
  meio?brl(meio.liquido_centavos):dados.liquido;
}
function mostrar(d){
 dados=d;filtro='';
 document.querySelectorAll('.tecla[data-meio]').forEach(t=>
  t.classList.toggle('ativa',t.dataset.meio===''));
 document.getElementById('liquido').textContent=d.liquido;
 document.getElementById('resumo').innerHTML=
  '<b>'+d.conciliados+' conciliados</b> de '+d.total_pedidos+' pedidos · '+
  d.divergencias+' divergência(s) · '+d.pendentes+' pendente(s) · '+
  d.duplicados_removidos+' duplicado removido<br>bruto '+brl(d.bruto_centavos)+
  ' − taxas '+brl(d.taxas_centavos)+' = <b>'+d.liquido+'</b><br>'+
  d.por_meio.map(m=>m.meio+': '+m.liquido).join(' · ')+
  '<br><i>simulação local com dados fictícios</i>';
 desenharPapel();
}
document.querySelectorAll('.tecla[data-meio]').forEach(t=>t.onclick=()=>{
 filtro=t.dataset.meio;
 document.querySelectorAll('.tecla[data-meio]').forEach(x=>
  x.classList.toggle('ativa',x===t));
 desenharPapel();
});
document.getElementById('tilintar').onclick=()=>{
 const j=document.getElementById('liquido');
 j.textContent='♪ tilim! ♪';setTimeout(()=>j.textContent=dados.liquido,700);
};
document.getElementById('imprimir').onclick=()=>window.print();
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('analisar').onclick=async()=>{
 const r=await fetch('/api/analisar',{method:'POST',
  body:document.getElementById('jsonl').value});
 const d=await r.json();
 document.getElementById('resultado').innerHTML=d.erro?
  '<p>⚠️ '+esc(d.erro)+'</p>':'<p>✅ '+d.conciliados+' conciliado(s), '+
  d.divergencias+' divergência(s), líquido '+esc(d.liquido)+'.</p>';
 if(!d.erro) mostrar(d);
};
</script></body></html>
"##;
