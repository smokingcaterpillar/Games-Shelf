const obter=(k,d)=>JSON.parse(localStorage[k]||d), gravar=(k,v)=>localStorage[k]=JSON.stringify(v);
let colecao="";
const colecoes=()=>obter("colecoes",'{"Favoritos":[]}');
function extraFiltro(j){return !colecao||(colecoes()[colecao]||[]).includes(j.chave)}
async function juntar(){
 const s=await invoke("sessoes"),porChave=new Map(),m=new Map();
 todos.forEach(j=>{if(j.appid==null){j.minutos=Math.max(j.minutos||0,s[j.chave]?.m||0);j.ultimo=j.ultimo||s[j.chave]?.u||0}});
 todos.sort((a,b)=>b.instalado-a.instalado).forEach(j=>{const ck=j.chave.toLowerCase();if(!porChave.has(ck))porChave.set(ck,j)});
 [...porChave.values()].forEach(j=>{const k=j.nome.toLowerCase().replace(/[^\p{L}\p{N}]/gu,""),o=m.get(k);if(!o)m.set(k,j);else if(o.launcher!==j.launcher)(o.tambem??=[]).push(j.launcher);else m.set(j.chave,j)});
 todos=[...m.values()];
}
const nav=el("nav");nav.id="col";$("jogos").before(nav);
function barra(){
 const c=colecoes(),bot=(t,f,on)=>{const b=el("button",t,on?"on":"");b.onclick=f;return b};
 const campo=el("input");campo.placeholder="+ Nova";campo.onkeydown=e=>{const n=campo.value.trim();if(e.key==="Enter"&&n){c[n]??=[];gravar("colecoes",c);barra();painel(lista[sel])}};
 nav.replaceChildren(el("b","COLEÇÕES"),bot(`Todos os jogos (${todos.length})`,()=>{colecao="";barra();desenhar()},!colecao),...Object.keys(c).map(n=>bot(`${n} (${c[n].length})`,()=>{colecao=n;barra();desenhar()},colecao===n)),campo);
}
const mais=el("div");$("tiles").before(mais);
async function painel(j){
 mais.replaceChildren();$("pasta").hidden=!j?.instalado;if(!j)return;
 $("pasta").onclick=()=>invoke("abrir_pasta",{pasta:j.pasta||j.caminho.replace(/[\\/][^\\/]*$/,"")});
 const st=el("select"),c=colecoes();["Sem status","Jogando","Zerado","Na fila","Abandonei"].forEach(o=>st.add(new Option(o)));
 st.value=obter("status","{}")[j.chave]||"Sem status";st.onchange=()=>gravar("status",{...obter("status","{}"),[j.chave]:st.value});
 const cs=el("div","","chips");Object.keys(c).forEach(n=>{const b=el("button",n,c[n].includes(j.chave)?"on":"");b.onclick=()=>{c[n]=c[n].includes(j.chave)?c[n].filter(x=>x!==j.chave):[...c[n],j.chave];gravar("colecoes",c);barra();painel(j)};cs.append(b)});
 const org=el("div","","org-row");org.append(st,cs);
 const ficha=el("div","","ficha");mais.append(org,ficha);
 const salvarM=f=>{localStorage.manuais=JSON.stringify(f(manuais()));carregar()};
 const ehManualSalvo=manuais().some(m=>m.chave===j.chave);
 if(j.launcher==="Manual"){
  const box=el("div","","acoes"),ren=el("button","Renomear"),conv=el("button","Marcar como Recomp"),rem=el("button","Remover da biblioteca");box.append(ren,conv,rem);mais.append(box);
  ren.onclick=()=>{const i=el("input");i.value=j.nome;box.replaceChildren(i);i.focus();i.onkeydown=e=>{if(e.key==="Enter"&&i.value.trim())salvarM(l=>l.map(m=>m.chave===j.chave?{...m,nome:i.value.trim()}:m));else if(e.key==="Escape")painel(j)}};
  conv.onclick=async()=>{
   try{
    const info=await invoke("recomp_inspecionar",{caminho:j.caminho});
    salvarM(l=>l.map(m=>m.chave===j.chave?{...m,launcher:"Recomp",console:info.console||"PC Port",repo:info.repo||undefined,mods_url:info.mods_url||undefined,mods_pasta:info.mods_pasta||undefined,local_capa:info.local_capa||undefined,local_hero:info.local_hero||undefined}:m));
    toast(j.nome+" convertido para Recomp!");
   }catch(e){toast("Erro: "+e)}
  };
  rem.onclick=()=>{if(!rem.dataset.ok){rem.dataset.ok=1;rem.textContent="Clique de novo para confirmar";return}
   const c2=colecoes();for(const n in c2)c2[n]=c2[n].filter(x=>x!==j.chave);gravar("colecoes",c2);
   const s=obter("status","{}");delete s[j.chave];gravar("status",s);toast(j.nome+" removido da biblioteca");salvarM(l=>l.filter(m=>m.chave!==j.chave))};
 }
 if(j.launcher==="Recomp"){
  const rbar=el("div","","recomp-bar");
  const bMods=el("button","📁 Pasta mods/");
  bMods.onclick=()=>invoke("recomp_abrir_mods",{pasta:j.pasta||j.caminho.replace(/[\\/][^\\/]*$/,""),exe:j.caminho||""}).catch(e=>toast("Erro: "+e));
  rbar.append(bMods);
  if(j.mods_url){
   const bHub=el("button","🌐 Mods");bHub.title="Abrir página de mods da comunidade";
   bHub.onclick=()=>invoke("abrir",{url:j.mods_url}).catch(()=>{});
   rbar.append(bHub);
  }
  const consoles=["N64","Xbox 360","PS2","GameCube","Dreamcast","SNES","PS1","Wii","PC Port"];
  const editarConsole=()=>{
   const selC=el("select");consoles.forEach(cn=>selC.add(new Option(cn)));
   const rm=obter("recompMeta","{}");selC.value=rm[j.chave]?.console||j.console||"N64";
   selC.onchange=()=>{const m2=obter("recompMeta","{}");m2[j.chave]={...m2[j.chave],console:selC.value};gravar("recompMeta",m2);j.console=selC.value;escolher(sel)};
   selC.onblur=()=>painel(j);
   rbar.append(selC);selC.focus();
  };
  const bCons=el("button","Console");bCons.title="Trocar selo do console";bCons.onclick=editarConsole;rbar.append(bCons);
  $("selo-console").onclick=editarConsole;
  mais.append(rbar);
  if(j.repo){
   const uk="rup:"+j.repo;
   if(!cache.has(uk))cache.set(uk,invoke("recomp_update",{repo:j.repo}).catch(()=>null));
   cache.get(uk).then(u=>{
    if(!u||!u.tag||lista[sel]?.chave!==j.chave)return;
    const bu=el("button",`⬆ Release ${u.tag}`,"rc-upd");bu.title=`Última versão no GitHub: ${u.name||u.tag}`;
    bu.onclick=()=>invoke("abrir",{url:u.url}).catch(()=>{});
    rbar.append(bu);
   });
  }
  if(ehManualSalvo){
   const box=el("div","","acoes"),ren=el("button","Renomear"),conv=el("button","Mover p/ Manual"),rem=el("button","Remover");box.append(ren,conv,rem);mais.append(box);
   ren.onclick=()=>{const i=el("input");i.value=j.nome;box.replaceChildren(i);i.focus();i.onkeydown=e=>{if(e.key==="Enter"&&i.value.trim())salvarM(l=>l.map(m=>m.chave===j.chave?{...m,nome:i.value.trim()}:m));else if(e.key==="Escape")painel(j)}};
   conv.onclick=()=>{salvarM(l=>l.map(m=>m.chave===j.chave?{...m,launcher:"Manual"}:m));toast(j.nome+" movido para Manual")};
   rem.onclick=()=>{if(!rem.dataset.ok){rem.dataset.ok=1;rem.textContent="Clique de novo";return}
    const c2=colecoes();for(const n in c2)c2[n]=c2[n].filter(x=>x!==j.chave);gravar("colecoes",c2);
    const s=obter("status","{}");delete s[j.chave];gravar("status",s);toast(j.nome+" removido da biblioteca");salvarM(l=>l.filter(m=>m.chave!==j.chave))};
  }
 }
 const campo=(rotulo,valores)=>{const c=el("div"),t=el("div","","tags");valores.forEach(v=>t.append(el("span",v)));c.append(el("small",rotulo),t);ficha.append(c)};
 if(j.tambem)campo("TAMBÉM NA",j.tambem);
 if(j.appid){const d=await invoke("detalhe",{id:j.appid});if(d&&lista[sel]?.chave===j.chave){$("tiles").prepend(mkTile(d.release_date?.date||"—","Lançamento","cal"),mkTile((d.developers||["—"]).join(", "),"Desenvolvedora","dev"))}}
 else{if(j.dev) $("tiles").prepend(mkTile(j.dev.join(", "),"Desenvolvedora","dev"));if(j.lancamento) $("tiles").prepend(mkTile(new Date(j.lancamento+"T12:00").toLocaleDateString("pt-BR"),"Lançamento","cal"))}
}
const escBase=escolher;escolher=i=>{escBase(i);painel(lista[sel])};
const tP=el("button","Promoções","aba");tP.id="tP";$("tR").after(tP);
const tela=el("button","","ico-btn");tela.title="Tela cheia";tela.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3"/></svg>';$("refresh").after(tela);
const cheia=()=>{document.body.classList.toggle("tv");invoke("tela_cheia")};tela.onclick=cheia;
const pg=el("main");pg.id="promo";pg.hidden=true;pg.innerHTML='<div id="pgrade"></div><aside><div id="parte" style="aspect-ratio:16/9;background:center/cover"></div><div class="info"><h2 id="pnome">Carregando…</h2><p id="ppreco"></p><button id="ploja" hidden>Ver na Steam</button></div></aside>';$("news").after(pg);
let ofertas;
async function promos(){
 ofertas??=await invoke("promocoes");
 const ver=o=>{$("pnome").textContent=o.nome;$("ppreco").textContent=`-${o.desconto}% · R$ ${(o.preco/100).toFixed(2).replace(".",",")}${o.desejado?" · na sua lista de desejos":""}`;const hi=hero(o.id);$("parte").style.backgroundImage=hi;setFundo(hi);$("ploja").hidden=false;$("ploja").onclick=()=>invoke("abrir",{url:`https://store.steampowered.com/app/${o.id}`})};
 $("pgrade").replaceChildren(...ofertas.map((o,idx)=>{const c=el("button","","capa"),q=el("span",o.nome,"quadro"),img=new Image();c.style.setProperty("--m",o.desejado?"#e8b923":cores.Steam);img.loading="lazy";foto(img,o.id,"capa","library_600x900.jpg");q.append(img);c.append(q,...moldura("Steam"),el("span",(o.desejado?"★ ":"")+"-"+o.desconto+"%","faixa"));if(idx<24){c.classList.add("anim-in");c.style.setProperty("--d",(idx*16)+"ms")}c.onclick=()=>ver(o);c.onmousemove=paralaxe;c.onmouseleave=()=>["--rx","--ry","--px","--py"].forEach(p=>c.style.removeProperty(p));return c}));
 if(ofertas[0])ver(ofertas[0]);else{$("pnome").textContent="Sem promoções (verifique a internet)";ofertas=undefined}
}
tP.onclick=()=>aba(3);
const abaBase=aba;aba=t=>{nav.hidden=t===1||t===3;pg.hidden=t!==3;tP.classList.toggle("on",t===3);if(t!==3)return abaBase(t);tab=3;$("busca").placeholder="Buscar na biblioteca...";$("filtro").hidden=$("modo").hidden=$("inst").hidden=$("ordem").hidden=false;$("news-ordem").hidden=true;["jogos","news","total"].forEach(i=>$(i).hidden=true);["tJ","tN","tR"].forEach(i=>$(i).classList.remove("on"));promos()};
const auto=el("button");const rot=()=>auto.textContent="Iniciar com o Windows: "+(localStorage.auto?"ligado":"desligado");rot();
auto.onclick=()=>{const l=!localStorage.auto;invoke("iniciar_com_windows",{ligar:l}).then(()=>{l?localStorage.auto="1":delete localStorage.auto;rot()})};$("s1").append(auto);

// ---------- SteamGridDB / Trocar arte ----------
async function statusSgdb(){
 const ok=await invoke("sgdb_status").catch(()=>false);
 $("st-sgdb").textContent=ok?"Configurada":"Não configurada";
 $("out-sgdb").hidden=!ok;
}
$("save-sgdb").onclick=()=>{
 const v=$("sgdb-chave").value.trim();
 if(!v){$("aviso").textContent="Cole a chave da SteamGridDB";return}
 invoke("sgdb_salvar",{chave:v}).then(()=>{$("sgdb-chave").value="";$("aviso").textContent="Chave da SteamGridDB salva!";statusSgdb()}).catch(e=>$("aviso").textContent=e);
};
$("out-sgdb").onclick=()=>invoke("sgdb_salvar",{chave:""}).then(()=>{$("aviso").textContent="Chave da SteamGridDB removida";statusSgdb()}).catch(e=>$("aviso").textContent=e);
statusSgdb();

const modal=el("div");modal.id="modal-arte";modal.hidden=true;
modal.innerHTML='<div class="modal-box"><div class="modal-topo"><h3 id="arte-titulo">Trocar arte</h3><button id="arte-fechar">Fechar</button></div><div class="modal-linha"><button class="aba on" data-t="capa">Capa</button><button class="aba" data-t="hero">Hero</button><button class="aba" data-t="logo">Logo</button><button id="arte-reset" style="margin-left:auto">Restaurar padrão</button></div><div class="modal-linha"><input id="arte-busca" placeholder="Nome do jogo na SteamGridDB"><button id="arte-buscar">Buscar</button></div><div id="arte-jogos"></div><div id="arte-msg"></div><div id="arte-grade"></div><div class="modal-linha"><input id="arte-url" placeholder="Ou cole uma URL https:// ou caminho local (.png/.jpg/.webp)"><button id="arte-aplicar">Aplicar</button></div></div>';
document.body.append(modal);

let arteJogo=null,arteTipo="capa",arteSgdbId=null;
async function aplicarArte(url){
 if(!arteJogo)return;
 try{
  const finalUrl=await invoke("arte_definir",{chave:arteJogo.chave,tipo:arteTipo,url});
  const prop=arteTipo==="capa"?"customCapa":arteTipo==="hero"?"customHero":"customLogo";
  todos.filter(x=>x.chave===arteJogo.chave).forEach(x=>x[prop]=finalUrl||undefined);
  arteJogo[prop]=finalUrl||undefined;
  $("arte-msg").textContent="Arte atualizada!";
  const k=arteJogo.chave;desenhar();const i=lista.findIndex(x=>x.chave===k);if(i>=0)escolher(i);
 }catch(e){$("arte-msg").textContent=String(e)}
}
async function carregarOpcoesArte(id){
 arteSgdbId=id;
 $("arte-msg").textContent="Carregando opções…";
 $("arte-grade").classList.toggle("wide",arteTipo!=="capa");
 $("arte-grade").replaceChildren();
 try{
  const res=await invoke("sgdb_buscar_artes",{sgdbId:id,tipo:arteTipo});
  if(!res.length){$("arte-msg").textContent="Nenhuma imagem encontrada para esse tipo.";return}
  $("arte-msg").textContent=`${res.length} opções — clique para aplicar:`;
  $("arte-grade").replaceChildren(...res.map(item=>{
   const b=el("button","","arte-op"+(arteTipo==="logo"?" logo":""));
   const img=new Image();img.loading="lazy";img.src=item.thumb||item.url;b.append(img);
   if(item.anim)b.append(el("span","ANIM","anim-badge"));
   b.onclick=()=>aplicarArte(item.url);
   return b;
  }));
 }catch(e){$("arte-msg").textContent=String(e)}
}
async function buscarSgdb(){
 const q=$("arte-busca").value.trim();
 if(!q)return;
 $("arte-msg").textContent="Buscando na SteamGridDB…";
 $("arte-jogos").replaceChildren();$("arte-grade").replaceChildren();
 try{
  const jogos=await invoke("sgdb_buscar_jogos",{nome:q});
  if(!jogos.length){$("arte-msg").textContent="Nenhum jogo encontrado na SteamGridDB.";return}
  $("arte-jogos").replaceChildren(...jogos.map((g,idx)=>{
   const b=el("button",g.name,idx===0?"on":"");
   b.onclick=()=>{[...$("arte-jogos").children].forEach(x=>x.classList.remove("on"));b.classList.add("on");carregarOpcoesArte(g.id)};
   return b;
  }));
  carregarOpcoesArte(jogos[0].id);
 }catch(e){$("arte-msg").textContent=String(e)}
}
function abrirTrocarArte(j){
 if(!j)return;
 arteJogo=j;arteTipo="capa";arteSgdbId=null;
 $("arte-titulo").textContent="Trocar arte — "+j.nome;
 $("arte-busca").value=j.nome;$("arte-url").value="";
 $("arte-jogos").replaceChildren();$("arte-grade").replaceChildren();$("arte-msg").textContent="";
 modal.querySelectorAll("[data-t]").forEach(b=>b.classList.toggle("on",b.dataset.t==="capa"));
 modal.hidden=false;
 invoke("sgdb_status").then(ok=>{if(ok)buscarSgdb();else $("arte-msg").textContent="Configure sua chave da SteamGridDB em ⚙ > Conta, ou cole uma URL/arquivo local abaixo."});
}
modal.querySelectorAll("[data-t]").forEach(b=>b.onclick=()=>{
 arteTipo=b.dataset.t;
 modal.querySelectorAll("[data-t]").forEach(x=>x.classList.toggle("on",x===b));
 if(arteSgdbId)carregarOpcoesArte(arteSgdbId);
});
$("arte-buscar").onclick=buscarSgdb;
$("arte-busca").onkeydown=e=>{if(e.key==="Enter")buscarSgdb()};
$("arte-aplicar").onclick=()=>aplicarArte($("arte-url").value);
$("arte-reset").onclick=()=>{
 if(!arteJogo)return;
 invoke("arte_limpar",{chave:arteJogo.chave}).then(()=>{
  todos.filter(x=>x.chave===arteJogo.chave).forEach(x=>x.customCapa=x.customHero=x.customLogo=undefined);
  arteJogo.customCapa=arteJogo.customHero=arteJogo.customLogo=undefined;
  $("arte-msg").textContent="Artes restauradas para o padrão.";
  const k=arteJogo.chave;desenhar();const i=lista.findIndex(x=>x.chave===k);if(i>=0)escolher(i);
 });
};
$("arte-fechar").onclick=()=>modal.hidden=true;
modal.onclick=e=>{if(e.target===modal)modal.hidden=true};
window.addEventListener("keydown",e=>{if(e.key==="Escape"&&!modal.hidden)modal.hidden=true});

const btnPin=el("button","","ico-btn");btnPin.id="btn-pin";btnPin.title="Fixar no topo";
btnPin.innerHTML='<svg viewBox="0 0 24 24" fill="currentColor"><path d="M16 3l5 5-2 2-2-1-4 4 1 5-2 2-4-4-5 5-1-1 5-5-4-4 2-2 5 1 4-4-1-2 2-2z"/></svg>';
const btnArte=el("button","","ico-btn");btnArte.id="btn-arte";btnArte.title="Trocar arte";
btnArte.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><path d="M12 2a10 10 0 0 0 0 20c1.1 0 2-.9 2-2 0-.5-.2-1-.5-1.3-.3-.3-.5-.8-.5-1.2 0-1.1.9-2 2-2h2.2A5.8 5.8 0 0 0 22 9.7C22 5.4 17.5 2 12 2z"/></svg>';
const btnNexus=el("button");btnNexus.id="btn-nexus";btnNexus.title="Abrir no Nexus Mods";
btnNexus.innerHTML='<img src="nexus.png" alt=""><span>Nexus</span>';
document.querySelector(".acoes").append(btnPin,btnArte,btnNexus);
btnArte.onclick=()=>abrirTrocarArte(lista[sel]);

// ---------- #53 Fixar no topo ----------
function syncPin(j){
 if(!j){btnPin.hidden=true;return}
 btnPin.hidden=false;
 const on=isFixado(j.chave);
 btnPin.classList.toggle("on",on);
 btnPin.title=on?"Desafixar do topo":"Fixar no topo";
}
btnPin.onclick=()=>{
 const j=lista[sel];if(!j)return;
 let f=fixados();f=f.includes(j.chave)?f.filter(x=>x!==j.chave):[j.chave,...f];
 localStorage.fixados=JSON.stringify(f);
 syncPin(j);
 const k=j.chave;desenhar();const i=lista.findIndex(x=>x.chave===k);if(i>=0)escolher(i);
};

// ---------- #57 Botão Nexus Mods ----------
btnNexus.onclick=()=>{
 const j=lista[sel];if(!j)return;
 som("ok");
 invoke("abrir",{url:`https://www.nexusmods.com/search/?gsearch=${encodeURIComponent(j.nome)}&gsearchtype=site_game`}).catch(()=>{});
};

// ---------- #32 Trailer (suporte HLS .m3u8 da Steam via hls.js) + #24 Notas Steam/Metacritic + #4 Tempo para zerar + #7 Conquistas Epic/GOG ----------
const btnTrailer=el("button","▶ Trailer");btnTrailer.id="btn-trailer";btnTrailer.hidden=true;$("arte").append(btnTrailer);
let trailerAtual="",hlsInst=null,hlsLoad=null;
function carregarHls(){
 if(window.Hls)return Promise.resolve(window.Hls);
 hlsLoad??=new Promise((ok,err)=>{const s=document.createElement("script");s.src="https://cdn.jsdelivr.net/npm/hls.js@1/dist/hls.min.js";s.onload=()=>ok(window.Hls);s.onerror=err;document.head.append(s)});
 return hlsLoad;
}
function fecharTrailer(){if(hlsInst){try{hlsInst.destroy()}catch{}hlsInst=null}$("trailer-box")?.remove()}
btnTrailer.onclick=async()=>{
 if(!trailerAtual)return;
 fecharTrailer();som("ok");
 const box=el("div");box.id="trailer-box";
 const v=document.createElement("video");v.controls=true;v.autoplay=true;v.playsInline=true;
 const x=el("button","✕ Fechar");x.id="trailer-close";x.onclick=fecharTrailer;
 box.append(v,x);$("arte").append(box);
 if(trailerAtual.includes(".m3u8")){
  try{
   const Hls=await carregarHls();
   if(Hls.isSupported()){hlsInst=new Hls();hlsInst.loadSource(trailerAtual);hlsInst.attachMedia(v);hlsInst.on(Hls.Events.MANIFEST_PARSED,()=>v.play().catch(()=>{}))}
   else if(v.canPlayType("application/vnd.apple.mpegurl")){v.src=trailerAtual}
   else toast("Seu WebView não suporta reprodução HLS");
  }catch{toast("Falha ao carregar player de trailer (verifique a internet)")}
 }else{v.src=trailerAtual}
};

const painelBase=painel;
painel=async j=>{
 fecharTrailer();btnTrailer.hidden=true;trailerAtual="";syncPin(j);btnNexus.hidden=!j;
 if(!j)return;
 const chave=j.chave;
 const ativo=()=>lista[sel]?.chave===chave;
 await painelBase(j);
 if(!ativo())return;
 const addTile=(val,lbl,ico,onClick)=>{$("tiles").append(mkTile(val,lbl,ico,onClick))};
 // Notas Steam & Metacritic (#24) e Trailer (#32)
 if(j.appid){
  const rk="rev"+j.appid;if(!cache.has(rk))cache.set(rk,invoke("avaliacoes",{id:j.appid}).catch(()=>null));
  const dk="det"+j.appid;if(!cache.has(dk))cache.set(dk,invoke("detalhe",{id:j.appid}).catch(()=>null));
  const [rv,d]=await Promise.all([cache.get(rk),cache.get(dk)]);
  if(!ativo())return;
  if(rv&&rv.total_reviews>0){
   const pct=Math.round((rv.total_positive/rv.total_reviews)*100);
   addTile(`${pct}% ${rv.review_score_desc||""}`,"Steam Reviews","star");
  }
  if(d?.metacritic?.score!=null){
   const sc=d.metacritic.score,sp=el("span",String(sc),"meta-score "+(sc>=75?"meta-ok":sc>=50?"meta-mid":"meta-bad"));
   addTile(sp,"Metacritic","star");
  }
  const mov=d?.movies?.[0];
  const murl=mov?.mp4?.["480"]||mov?.mp4?.max||mov?.webm?.["480"]||mov?.webm?.max||mov?.hls_h264||"";
  if(murl){trailerAtual=murl;btnTrailer.hidden=false}
 }
 // Tempo para zerar / HowLongToBeat (#4)
 const hk="hltb:"+j.nome.toLowerCase();
 if(!cache.has(hk))cache.set(hk,invoke("hltb",{nome:j.nome}).catch(()=>null));
 const h=await cache.get(hk);
 if(!ativo())return;
 if(h&&(h.main>0||h.extra>0||h.completionist>0)){
  const parts=[h.main>0?`Main ${h.main}h`:"",h.extra>0?`+Extra ${h.extra}h`:"",h.completionist>0?`100% ${h.completionist}h`:""].filter(Boolean).join(" · ");
  addTile(parts,h.fonte==="IGDB"?"Tempo p/ zerar (IGDB)":"HowLongToBeat","clock");
 }else{
  addTile("Ver tempo ↗","HowLongToBeat","clock",()=>invoke("abrir",{url:`https://howlongtobeat.com/?q=${encodeURIComponent(j.nome)}`}).catch(()=>{}));
 }
 // Conquistas Epic / GOG (#7)
 if(!j.appid&&(j.launcher==="Epic"||j.launcher==="GOG")){
  const ck="ach:"+j.chave;
  if(!cache.has(ck))cache.set(ck,invoke(j.launcher==="GOG"?"conquistas_gog":"conquistas_epic",j.launcher==="GOG"?{id:j.chave}:{chave:j.chave,namespace:j.namespace||null}).catch(()=>[]));
  const c=await cache.get(ck);
  if(!ativo())return;
  if(c&&c.length){
   const n=c.filter(x=>x[0]).length,br=el("div","","barra"),ii=el("i"),ic=el("div","","icones");
   ii.style.width=n/c.length*100+"%";br.append(ii);
   c.sort((a,b)=>b[0]-a[0]).slice(0,12).forEach(([,nome,url])=>{if(url){const m=el("img");m.src=url;m.title=m.alt=nome;ic.append(m)}});
   $("conq").replaceChildren(el("p",`Conquistas ${n}/${c.length}`),br,ic);
  }else{
   $("conq").replaceChildren(el("small",`Sem conquistas disponíveis para este jogo na ${j.launcher}.`));
  }
 }
};

// ---------- #1 IGDB Modo de jogo ----------
async function statusIgdb(){
 const ok=await invoke("igdb_status").catch(()=>false);
 $("st-igdb").textContent=ok?"Configurado":"Não configurado";
 $("out-igdb").hidden=!ok;
 modosCache=await invoke("igdb_cache").catch(()=>({}));
}
$("save-igdb").onclick=async()=>{
 const id=$("igdb-id").value.trim(),sec=$("igdb-sec").value.trim();
 if(!id||!sec){$("aviso").textContent="Informe Client ID e Client Secret da Twitch/IGDB";return}
 try{
  await invoke("igdb_salvar",{clientId:id,clientSecret:sec});
  $("igdb-id").value=$("igdb-sec").value="";
  $("aviso").textContent="IGDB salvo! Buscando modos de jogo…";
  await statusIgdb();
  modosCache=await invoke("igdb_modos",{nomes:[...new Set(todos.map(j=>j.nome))]});
  $("aviso").textContent="Modos de jogo atualizados!";desenhar();
 }catch(e){$("aviso").textContent=String(e)}
};
$("out-igdb").onclick=()=>invoke("igdb_salvar",{clientId:"",clientSecret:""}).then(()=>{$("aviso").textContent="IGDB removido";statusIgdb()});
statusIgdb();

// ---------- #50 Sons de navegação (Web Audio API — Sci-Fi Cinema FM, mouse/teclado/gamepad) ----------
let audioCtx=null,masterGain=null,dryGain=null,hallBus=null,noiseBuffer=null,lastHover=null;
const somOn=()=>localStorage.somLigado!=="0";
const somVol=()=>Number(localStorage.somVolume??60)/100;
function createReverb(ctx,duration,decay){
 const len=Math.floor(ctx.sampleRate*duration),buf=ctx.createBuffer(2,len,ctx.sampleRate);
 for(let ch=0;ch<2;ch++){const d=buf.getChannelData(ch);for(let i=0;i<len;i++)d[i]=(Math.random()*2-1)*Math.pow(1-i/len,decay)}
 const c=ctx.createConvolver();c.buffer=buf;return c;
}
function createNoiseBuffer(ctx,dur){
 const len=Math.floor(ctx.sampleRate*dur),buf=ctx.createBuffer(1,len,ctx.sampleRate),d=buf.getChannelData(0);
 for(let i=0;i<len;i++)d[i]=Math.random()*2-1;
 return buf;
}
function ensureAudio(){
 if(!audioCtx){
  audioCtx=new(window.AudioContext||window.webkitAudioContext)();
  masterGain=audioCtx.createGain();masterGain.gain.value=somVol();masterGain.connect(audioCtx.destination);
  dryGain=audioCtx.createGain();dryGain.gain.value=0.92;dryGain.connect(masterGain);
  const hallWet=audioCtx.createGain();hallWet.gain.value=0.34;
  hallBus=createReverb(audioCtx,1.1,2.6);hallBus.connect(hallWet);hallWet.connect(masterGain);
  noiseBuffer=createNoiseBuffer(audioCtx,0.6);
 }
 if(audioCtx.state==="suspended")audioCtx.resume().catch(()=>{});
 masterGain.gain.setTargetAtTime(somVol(),audioCtx.currentTime,0.01);
 return audioCtx;
}
function sendBus(node,bus="dry",wet=1){
 node.connect(dryGain);
 if(bus==="hall"&&wet>0){const g=audioCtx.createGain();g.gain.value=wet;node.connect(g);g.connect(hallBus)}
}
function tone(type,f0,f1,dur,gain,delay=0,attack=0.004,bus="dry",wet=1){
 const t0=audioCtx.currentTime+delay,osc=audioCtx.createOscillator(),env=audioCtx.createGain();
 osc.type=type;osc.frequency.setValueAtTime(f0,t0);
 if(f1!==f0)osc.frequency.exponentialRampToValueAtTime(Math.max(20,f1),t0+dur);
 env.gain.setValueAtTime(0.0001,t0);env.gain.linearRampToValueAtTime(gain,t0+attack);env.gain.exponentialRampToValueAtTime(0.0001,t0+Math.max(dur,attack+0.01));
 osc.connect(env);sendBus(env,bus,wet);osc.start(t0);osc.stop(t0+dur+0.05);
}
function noiseSweep(dur,f0,f1,q,gain,delay=0,type="bandpass",bus="dry",wet=0.6){
 const t0=audioCtx.currentTime+delay,src=audioCtx.createBufferSource(),flt=audioCtx.createBiquadFilter(),env=audioCtx.createGain();
 src.buffer=noiseBuffer;flt.type=type;flt.frequency.setValueAtTime(f0,t0);
 if(f1!==f0)flt.frequency.exponentialRampToValueAtTime(Math.max(40,f1),t0+dur);
 flt.Q.setValueAtTime(q,t0);
 env.gain.setValueAtTime(0.0001,t0);env.gain.linearRampToValueAtTime(gain,t0+0.003);env.gain.exponentialRampToValueAtTime(0.0001,t0+dur);
 src.connect(flt);flt.connect(env);sendBus(env,bus,wet);src.start(t0);src.stop(t0+dur+0.03);
}
function fmVoice(carrierFreq,modFreq,idxStart,idxEnd,dur,gain,delay=0,bus="hall",wet=1.0,attack=0.008){
 const t0=audioCtx.currentTime+delay,car=audioCtx.createOscillator(),mod=audioCtx.createOscillator(),modGain=audioCtx.createGain(),env=audioCtx.createGain();
 car.type="sine";mod.type="sine";
 car.frequency.setValueAtTime(carrierFreq,t0);mod.frequency.setValueAtTime(modFreq,t0);
 modGain.gain.setValueAtTime(idxStart,t0);modGain.gain.exponentialRampToValueAtTime(Math.max(1,idxEnd),t0+dur);
 env.gain.setValueAtTime(0.0001,t0);env.gain.linearRampToValueAtTime(gain,t0+attack);env.gain.exponentialRampToValueAtTime(0.0001,t0+dur);
 mod.connect(modGain);modGain.connect(car.frequency);car.connect(env);sendBus(env,bus,wet);
 mod.start(t0);car.start(t0);mod.stop(t0+dur+0.05);car.stop(t0+dur+0.05);
}
function sawSweep(freqs,fStart,fPeak,fEnd,q,dur,gain,delay=0,bus="hall",wet=1.0){
 const t0=audioCtx.currentTime+delay,flt=audioCtx.createBiquadFilter(),env=audioCtx.createGain();
 flt.type="lowpass";flt.Q.setValueAtTime(q,t0);flt.frequency.setValueAtTime(fStart,t0);
 flt.frequency.exponentialRampToValueAtTime(fPeak,t0+dur*0.28);flt.frequency.exponentialRampToValueAtTime(Math.max(60,fEnd),t0+dur);
 env.gain.setValueAtTime(0.0001,t0);env.gain.linearRampToValueAtTime(gain,t0+Math.min(0.05,dur*0.2));env.gain.exponentialRampToValueAtTime(0.0001,t0+dur);
 flt.connect(env);sendBus(env,bus,wet);
 freqs.forEach(f=>{const osc=audioCtx.createOscillator();osc.type="sawtooth";osc.frequency.setValueAtTime(f,t0);osc.connect(flt);osc.start(t0);osc.stop(t0+dur+0.05)});
}
function som(tipo="tick"){
 if(!somOn()||somVol()<=0)return;
 try{
  ensureAudio();
  if(tipo==="ok"){
   sawSweep([220,329.63],950,1100,320,1.2,0.13,0.045,0,"hall",0.65);
   fmVoice(523.25,1046.5,95,8,0.12,0.075,0,"hall",0.75,0.005);
   fmVoice(783.99,1568,70,6,0.14,0.055,0.028,"hall",0.85,0.006);
  }else if(tipo==="play"){
   tone("sine",95,42,0.65,0.30,0,0.012,"hall",0.8);
   sawSweep([110,110.8,165,220],250,3400,600,2.4,0.85,0.12,0.01,"hall",1.2);
   noiseSweep(0.45,400,2800,1.1,0.07,0.02,"bandpass","hall",1.2);
   fmVoice(440,880,300,20,0.60,0.055,0.06,"hall",1.2,0.02);
  }else if(tipo==="pin"){
   fmVoice(659.25,1318.5,240,12,0.32,0.095,0,"hall",1.2,0.015);
   fmVoice(987.77,1975.5,200,10,0.38,0.08,0.08,"hall",1.2,0.015);
  }else if(tipo==="back"){
   sawSweep([220,98],1400,1400,180,2.6,0.20,0.12,0,"hall",0.9);
  }else if(tipo==="tab"){
   noiseSweep(0.18,300,2200,2.2,0.11,0,"bandpass","hall",0.9);
   fmVoice(165,330,140,12,0.14,0.10,0,"hall",0.8,0.006);
  }else{
   const j=0.975+Math.random()*0.05;
   fmVoice(320*j,640*j,180,10,0.08,0.18,0,"hall",0.9,0.004);
  }
 }catch{}
}
document.addEventListener("pointerenter",e=>{
 const elH=e.target.closest?.(".capa,.news-card,.sidebar-item,header .aba,.ico-btn,#col button");
 if(elH&&elH!==lastHover){lastHover=elH;som("tick")}
},true);
document.addEventListener("pointerdown",e=>{
 const btn=e.target.closest?.("button,select");
 if(!btn||btn.id==="som-btn")return;
 if(btn.id==="play")som("play");
 else if(btn.id==="btn-pin")som("pin");
 else if(btn.classList.contains("aba"))som("tab");
 else if(/fechar|cancel|remover|out-|trailer-close/i.test(btn.id))som("back");
 else som("ok");
},true);
const somCfg=el("div","","som-cfg");
somCfg.innerHTML='<b>Sons de navegação</b><label><input type="checkbox" id="som-chk"> Ativar sons estilo console</label><label>Volume <input type="range" id="som-vol" min="0" max="100"></label>';
$("s2").append(somCfg);
$("som-chk").checked=somOn();$("som-vol").value=String(localStorage.somVolume??60);
$("som-chk").onchange=e=>{localStorage.somLigado=e.target.checked?"1":"0";syncSomBtn();som("ok")};
$("som-vol").oninput=e=>{localStorage.somVolume=e.target.value;if(masterGain&&audioCtx)masterGain.gain.setTargetAtTime(somVol(),audioCtx.currentTime,0.01)};

// ---------- v21 Spotlight de vidro + opção Reduzir animações ----------
document.addEventListener("pointermove",e=>{
 const p=e.target.closest?.("#tiles > div,#tiles > button,.news-card,#ult button,.disco");
 if(!p)return;
 const r=p.getBoundingClientRect();
 p.style.setProperty("--mx",(e.clientX-r.left)+"px");
 p.style.setProperty("--my",(e.clientY-r.top)+"px");
},{passive:true});
const animCfg=el("div","","som-cfg");
animCfg.innerHTML='<b>Animações</b><label><input type="checkbox" id="anim-red"> Reduzir animações</label>';
$("s2").append(animCfg);
const aplicarStill=on=>document.documentElement.classList.toggle("still",!!on);
$("anim-red").checked=localStorage.reduzirAnim==="1";
aplicarStill($("anim-red").checked);
$("anim-red").onchange=e=>{localStorage.reduzirAnim=e.target.checked?"1":"0";aplicarStill(e.target.checked);som("ok")};

// ---------- #14 Barra de legenda Gamepad + botão de som ----------
const gpBar=el("footer");gpBar.id="gamepad-bar";
gpBar.innerHTML='<div class="gp-hints"><span><kbd>A</kbd>Abrir/Jogar</span><span><kbd>B</kbd>Voltar</span><span><kbd>X</kbd>Ordenar</span><span><kbd>Y</kbd>Filtro</span><span><kbd>LB</kbd><kbd>RB</kbd>Abas</span><span><kbd>View</kbd>Tela cheia</span></div><button id="som-btn" title="Ligar/desligar sons"></button>';
document.body.append(gpBar);
function syncSomBtn(){$("som-btn").textContent=somOn()?"🔊 Som":"🔇 Mudo"}
$("som-btn").onclick=()=>{localStorage.somLigado=somOn()?"0":"1";$("som-chk").checked=somOn();syncSomBtn();if(somOn())som("ok")};
syncSomBtn();

// Gamepad completo em Configurações, modal Trocar arte e Promoções
let gpPrev=[];
function controleExtra(){
 const p=[...navigator.getGamepads()].find(Boolean);
 if(p&&document.hasFocus()){
  const b=p.buttons.map(x=>x.pressed),novo=i=>b[i]&&!gpPrev[i];
  if(novo(1)){
   som("back");
   if(!modal.hidden)modal.hidden=true;
   else if(!$("painel").hidden)$("painel").hidden=true;
   else if(tab!==0)aba(0);
  }
  if(!modal.hidden&&novo(0)){const f=modal.querySelector(".arte-op:focus");if(f)f.click()}
  if(novo(4)||novo(5))som("tab");
  gpPrev=b;
 }
 requestAnimationFrame(controleExtra);
}
controleExtra();

// ---------- Recomps: pastas monitoradas, tipo/console e capas automáticas ----------
$("mtipo").onchange=()=>{$("mconsole").hidden=$("mtipo").value!=="Recomp"};
let recompPastasCache=[];
async function renderRecompDirs(){
 recompPastasCache=await invoke("recomp_pastas").catch(()=>[]);
 const box=$("recomp-dirs");box.replaceChildren();
 if(!recompPastasCache.length){box.append(el("small","Nenhuma pasta adicionada ainda."));return}
 recompPastasCache.forEach(p=>{
  const chip=el("span","","recomp-chip"),x=el("button","×");x.title="Remover pasta";
  x.onclick=async()=>{
   const next=recompPastasCache.filter(d=>d!==p);
   await invoke("recomp_salvar_pastas",{pastas:next});
   await renderRecompDirs();carregar();
  };
  chip.append(el("span",p),x);box.append(chip);
 });
}
$("add-recomp-dir").onclick=async()=>{
 const v=$("recomp-dir").value.trim().replace(/^"|"$/g,"");
 if(!v){$("aviso").textContent="Informe o caminho da pasta de Recomps";return}
 await invoke("recomp_salvar_pastas",{pastas:[...recompPastasCache,v]});
 $("recomp-dir").value="";
 $("aviso").textContent="Pasta de Recomps adicionada!";
 await renderRecompDirs();carregar();
};
renderRecompDirs();

const autoArteFeita=new Set();
window.autoArteRecomps=async listaJogos=>{
 const alvo=listaJogos.filter(j=>j.launcher==="Recomp"&&!j.customCapa&&!j.capa&&!autoArteFeita.has(j.chave));
 for(const j of alvo){
  autoArteFeita.add(j.chave);
  try{
   const res=await invoke("auto_arte",{chave:j.chave,nome:j.nome,localCapa:j.local_capa||null,localHero:j.local_hero||null});
   if(res&&(res.capa||res.hero||res.logo)){
    todos.filter(x=>x.chave===j.chave).forEach(x=>{
     if(res.capa)x.customCapa=res.capa;
     if(res.hero)x.customHero=res.hero;
     if(res.logo)x.customLogo=res.logo;
    });
    const k=lista[sel]?.chave;desenhar();const i=lista.findIndex(x=>x.chave===k);if(i>=0)escolher(i);
   }
  }catch{}
 }
};

barra();
carregar().catch(e=>{$("nome").textContent="Erro: "+e});
