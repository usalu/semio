const translations = {
  en:{eyebrow:"Interactive proof of concept",title:"Wave Function Collapse",scope:"A standalone Grid2D experiment using directional road connections. This demonstrates constraint propagation and seeded search; it is not the production WFC application.",settings:"Settings",size:"Grid size",seed:"Seed",tile:"Tile to pin",instructions:"Choose a tile, then select a cell to pin it. Select the same cell again to clear it. Pins are outlined in yellow.",solve:"Solve",cancel:"Cancel",clear:"Clear pins",preview:"Live preview",pinned:"Pinned cell",ready:"Ready. Add pins or start solving.",running:"Solving",solved:"Solved",contradiction:"No solution for these pins",limit:"Search limit reached",cancelled:"Cancelled",operations:"operations",backtracks:"backtracks",cell:"Cell",unresolved:"unresolved",tiles:["Empty","Vertical","Horizontal","North east","East south","South west","West north","North east south","East south west","South west north","West north east","Crossing"]},
  de:{eyebrow:"Interaktiver Machbarkeitsnachweis",title:"Wave Function Collapse",scope:"Ein eigenständiges Grid2D-Experiment mit gerichteten Strassenverbindungen. Es zeigt Constraint-Propagation und eine Suche mit Startwert; es ist nicht die produktive WFC-Anwendung.",settings:"Einstellungen",size:"Rastergrösse",seed:"Startwert",tile:"Zu fixierende Kachel",instructions:"Kachel wählen und ein Feld auswählen, um es zu fixieren. Dasselbe Feld erneut auswählen, um die Fixierung zu lösen. Fixierte Felder sind gelb umrandet.",solve:"Lösen",cancel:"Abbrechen",clear:"Fixierungen löschen",preview:"Live-Vorschau",pinned:"Fixiertes Feld",ready:"Bereit. Fixierungen hinzufügen oder Lösung starten.",running:"Löst",solved:"Gelöst",contradiction:"Keine Lösung für diese Fixierungen",limit:"Suchgrenze erreicht",cancelled:"Abgebrochen",operations:"Operationen",backtracks:"Rücksprünge",cell:"Feld",unresolved:"offen",tiles:["Leer","Senkrecht","Waagrecht","Nord Ost","Ost Süd","Süd West","West Nord","Nord Ost Süd","Ost Süd West","Süd West Nord","West Nord Ost","Kreuzung"]}
};
const $ = id => document.getElementById(id);
let lang, pins = {}, solver, running = false, domains, generation = 0, last;
const t = key => translations[lang][key];
function setLanguage(value) {
  lang = value; document.documentElement.lang = value; $("welcome").hidden = true; $("app").hidden = false;
  document.querySelectorAll("[data-t]").forEach(el => el.textContent = t(el.dataset.t));
  const selected = $("tile").value || "1";
  $("tile").replaceChildren(...t("tiles").map((name,i) => {const option=document.createElement("option");option.value=i;option.textContent=name;return option;}));
  $("tile").value = selected; render(); showStatus(last);
}
function showStatus(result) {
  $("status").textContent = result ? `${t(result.status)} · ${result.operations} ${t("operations")} · ${result.backtracks} ${t("backtracks")}` : t("ready");
}
function reset() { generation++; running=false; $("solve").disabled=false; $("cancel").disabled=true; domains=null; last=null; render(); showStatus(); }
function render() {
  if (!lang) return;
  const size=Number($("size").value), all=(1 << model.tiles.length)-1;
  $("board").style.gridTemplateColumns=`repeat(${size}, 1fr)`;
  $("board").setAttribute("aria-label",t("preview"));
  if ($("board").children.length !== size*size) {
    const cells=[];
    for(let i=0;i<size*size;i++) {
      const button=document.createElement("button");
      button.type="button";
      button.addEventListener("click",()=>{if(running)return;const chosen=Number($("tile").value);if(pins[i]===chosen)delete pins[i];else pins[i]=chosen;reset();});
      cells.push(button);
    }
    $("board").replaceChildren(...cells);
  }
  for(let i=0;i<size*size;i++) {
    const mask=domains ? domains[i] : (pins[i] === undefined ? all : 1 << pins[i]);
    const singleton=mask && !(mask & (mask-1)), tile=singleton ? Math.log2(mask) : -1;
    const button=$("board").children[i];button.className="cell"+(pins[i] !== undefined ? " pinned" : "")+(mask === 0 ? " contradiction" : !singleton ? " unresolved" : "");
    button.setAttribute("aria-label",`${t("cell")} ${i%size+1}, ${Math.floor(i/size)+1}: ${tile >= 0 ? t("tiles")[tile] : t("unresolved")}${pins[i] !== undefined ? ", "+t("pinned") : ""}`);
    if (tile >= 0) { const edges=model.tiles[tile].edges; button.innerHTML=`<svg viewBox="0 0 100 100" aria-hidden="true"><rect width="100" height="100" fill="#294b42"/><path d="${edges[0]?"M50 50V0 ":""}${edges[1]?"M50 50H100 ":""}${edges[2]?"M50 50V100 ":""}${edges[3]?"M50 50H0 ":""}" stroke="#e9d8a4" stroke-width="24" fill="none"/>${edges.some(Boolean)?'<circle cx="50" cy="50" r="12" fill="#e9d8a4"/>':""}</svg>`; }
    else button.replaceChildren();
  }
}
$("language").addEventListener("change",e=>{if(e.target.value)setLanguage(e.target.value);});
$("switchLanguage").addEventListener("click",()=>setLanguage(lang==="en"?"de":"en"));
$("size").addEventListener("change",()=>{pins={};reset();});
$("clear").addEventListener("click",()=>{pins={};reset();});
$("cancel").addEventListener("click",()=>{generation++;running=false;$("solve").disabled=false;$("cancel").disabled=true;last={...last,status:"cancelled"};showStatus(last);});
$("solve").addEventListener("click",()=>{
  const seed=Number($("seed").value);
  if (!Number.isInteger(seed)||seed<0||seed>4294967295) {$("seed").reportValidity();return;}
  generation++;const current=generation,size=Number($("size").value);solver=WfcPoc.create(model,size,size,pins,seed);last={status:"running",operations:0,backtracks:0};running=true;$("solve").disabled=true;$("cancel").disabled=false;showStatus(last);
  function frame(){if(current!==generation)return;last=solver.step(35);domains=last.domains;render();showStatus(last);if(last.status==="running")requestAnimationFrame(frame);else{running=false;$("solve").disabled=false;$("cancel").disabled=true;}}
  requestAnimationFrame(frame);
});
