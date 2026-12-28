const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [inputFile,keys,bp]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⌨️keyboard/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/👆️board-pointer-and-keyboard/🟦️.ts"];
const read=p=>fs.readFileSync(p,"utf8");
const compile=source=>ts.transpileModule(source.replace(/^import .*$/gm,""),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
async function main(){
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const page=await browser.newPage();
  await page.setContent('<button id="before">Start</button><div data-slot="window" data-active="true" id="a"><canvas id="board" tabindex="0"></canvas><input id="field"></div><div data-slot="window" id="b"><canvas id="other" tabindex="0"></canvas></div><button id="after">End</button>');
  await page.evaluate(({source,hook})=>{
   const api={};
   Function("exports",source)(api);
   const report=window.report={edits:[],changed:false};
   for(const id of ["board","other"]){
    const session={cancelAreaSelect:()=>{report.edits.push(id+":cancel");return true},brushCycleCandidate:forward=>{if(report.changed)report.edits.push(id+":"+(forward?"next":"previous"));return report.changed},renderFrame(){}};
    const noop=()=>{};
    const env={...api,canvasRef:{current:document.querySelector("#"+id)},sessionRef:{current:session},useEffect:f=>f(),hoverActiveRef:{current:true},suggestionMenuOwnsThisWindow:false,readUtility:()=>"brush",scene:{interactive:true},peerScope:{},peerRef:{},node:{},dispatchBufferedEvents:noop,flushBoardEvents:noop,settleGestureEnd:noop,notifyBoardPeersGestureEnded:noop,endBoardPeerGesture:noop};
    Function(...Object.keys(env),hook)(...Object.values(env));
   }
  },{source:compile(read(inputFile)+String.fromCharCode(10)+read(keys)),hook:compile(read(bp).split("//#region Keyboard")[1].split("//#endregion Keyboard")[0])});
  const press=async(key,focus)=>{await page.keyboard.press(key);assert.equal(await page.evaluate(()=>document.activeElement.id),focus)};
  await page.focus("#before");
  await press("Tab","board");
  await press("Tab","field");
  await page.evaluate(()=>window.report.changed=true);
  await press("Escape","field");
  await press("Tab","other");
  await press("Tab","other");
  await press("Shift+Tab","other");
  await press("Escape","other");
  await page.evaluate(()=>window.report.changed=false);
  await press("Tab","after");
  await page.focus("#board");
  await press("Escape","board");
  await press("Shift+Tab","before");
  assert.deepEqual(await page.evaluate(()=>window.report.edits),["other:next","other:previous","other:cancel","board:cancel"]);
  await page.evaluate(source=>{
    const api={};
    const report=window.report;
    report.trace=[];
    report.pending=true;
    const queue={committing:{now:false}};
    const env={exports:api,useEffect:f=>f(),useRef:current=>({current}),useHeldInputFlushV1:()=>queue};
    Function(...Object.keys(env),source)(...Object.values(env));
    const pending=()=>report.pending;
    queue.held=api.createHeldInputV1(pending,e=>e.press,()=>{throw Error("overflow")});
    report.finish=()=>{report.pending=false;queue.held.flush(e=>e.deliver())};
    const canvas=document.querySelector("#board");
    api.useHeldViewportInputV1({current:canvas.parentElement},null,"en",{pending},pending);
    for(const type of ["pointerdown","pointermove","pointerup"])canvas.addEventListener(type,e=>{if(e.buttons||type==="pointerup")report.trace.push([e.type,e.clientX])});
  },compile([inputFile,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🟦️.ts"].map(read).join("\n")));
  const box=await page.locator("#board").boundingBox();
  const start=Math.round(box.x+20),end=Math.round(box.x+box.width+40);
  await page.mouse.move(start,box.y+30);
  await page.mouse.down();
  await page.mouse.move(end,box.y+30);
  await page.mouse.up();
  assert.deepEqual(await page.evaluate(()=>window.report.trace),[]);
  assert.deepEqual(await page.evaluate(()=>{window.report.finish();return window.report.trace}),[["pointerdown",start],["pointermove",end],["pointerup",end]]);
  console.log("Chromium two-board keyboard, traversal and held drag outside the canvas passed");
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
