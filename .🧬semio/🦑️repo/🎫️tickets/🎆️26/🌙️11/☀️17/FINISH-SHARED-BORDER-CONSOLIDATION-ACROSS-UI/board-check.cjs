const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const {window}=new (require("jsdom").JSDOM)("<!doctype html><body></body>");
Object.assign(globalThis,{window,document:window.document,Node:window.Node,Element:window.Element,HTMLElement:window.HTMLElement,KeyboardEvent:window.KeyboardEvent,fireEvent:require("@testing-library/dom").fireEvent});
const source=file=>fs.readFileSync(file,"utf8");
const load=src=>{
 const out={};
 Function("exports",ts.transpileModule(src,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText)(out);
 return out;
};
Object.assign(globalThis,load(source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts")));
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/👆️board-pointer-and-keyboard/🟦️.ts",fixture="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🧪️tests/🧩️component/keys.json",keyFile="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⌨️keyboard/🟦️.ts";
if(fs.existsSync(keyFile)) Object.assign(globalThis,load(source(keyFile).replace(/^import .*$/gm,"")));
const src=source(file).split("//#region Keyboard")[1].split("//#endregion Keyboard")[0];
const failures=[];
for(const c of JSON.parse(source(fixture))){
 document.body.innerHTML='<div data-slot="window" data-active="true" id="a"><div><canvas tabindex="0"></canvas><input><button></button><div role="dialog"></div></div></div><div data-slot="window" id="b"></div>';
 const find=s=>document.querySelector(s), canvas=find("canvas");
 const target=find(({dialog:'[role="dialog"]',other:"#b"})[c.origin]||c.origin||"canvas");
 const cleanup=[];
 let result="pass",renders=0,flushes=0;
 const session={cancelAreaSelect:()=>{if(c.changed)result="cancel";return c.changed},brushCycleCandidate:c.missing?undefined:(forward)=>{if(c.changed)result=forward?"next":"previous";return c.changed},renderFrame:()=>renders++};
 const noop=()=>{};
 const env={useEffect:f=>cleanup.push(f()),canvasRef:{current:canvas},containerRef:{current:canvas.parentNode},sessionRef:{current:session},hoverActiveRef:{current:c.hover},suggestionMenuOwnsThisWindowRef:{current:c.menu},suggestionMenuOwnsThisWindow:c.menu,scene:{interactive:true,activeUtility:c.armed?"brush":null},peerScope:{},peerRef:{},node:{},dispatch:noop,dispatchBufferedEvents:()=>flushes++,flushBoardEvents:()=>flushes++,settleGestureEnd:noop,notifyBoardPeersGestureEnded:noop,endBoardPeerGesture:noop};
 Function(...Object.keys(env),ts.transpileModule(src,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText)(...Object.values(env));
 const event=new KeyboardEvent("keydown",{key:c.key,shiftKey:c.shift,ctrlKey:c.modified,isComposing:c.composing,bubbles:true,cancelable:true});
 if(c.handled)event.preventDefault();
 fireEvent(target,event);
 cleanup.forEach(f=>f?.());
 const consumed=c.expected!=="pass";
 if(result!==c.expected||event.defaultPrevented!==!!(c.handled||consumed)||renders!==Number(consumed)||flushes!==Number(consumed))failures.push(c.name);
}
console.log("Board key failures",failures);
assert.deepEqual(failures,[]);
