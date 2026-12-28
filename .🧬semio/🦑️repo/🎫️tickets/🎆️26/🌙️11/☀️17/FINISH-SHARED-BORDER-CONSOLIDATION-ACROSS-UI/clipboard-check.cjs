const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
function check(){
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/✂️ink-edit-and-clipboard/🧪️tests/clipboard.json"));
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/✂️ink-edit-and-clipboard/🟦️.ts";
const ports={"../../📂️editor-files/🟦️.ts":load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts",{"../⚛️react-port/🟦️.ts":React}),"../../⚛️react-port/🟦️.ts":React,"../../⌨️editor-input/🟦️.ts":load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts",{}),"../../🗣️Interpreter/🖱️surface-menu/🟦️.ts":{},"../📐️ink-geometry/🟦️.ts":{createInkHostId:()=>"id",inkMaybeSnapWorldPoint:()=>[0,0],screenToWorld:()=>[0,0]},"../🌳️ink-document-ops/🟦️.ts":{createInkItemByKind:kind=>({id:"img",kind})}};
const {useInkEditAndClipboard}=load(file,ports);
const errors=[];
for(const {change,reads,writes} of cases){
 const readers=[],sent=[];
 global.FileReader=class{readAsDataURL(){this.result="data:image/png;base64,AA==";readers.push(this)}abort(){this.aborted=true}};
 const atomicGesture=(...args)=>sent.push(args);
 const source=fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/✂️ink-edit-and-clipboard/🧪️tests/clipboard.test.tsx","utf8");
 const {Surface}=load("paste.tsx",{react:React,hook:{useInkEditAndClipboard},test:{change,atomicGesture}},'import {useRef} from "react";import {useInkEditAndClipboard} from "hook";import {change,atomicGesture} from "test";export function Surface'+source.split("function Surface")[1].split("  const view =")[0]);
 const view=render(React.createElement(Surface,{next:"initial"}));
 fireEvent.paste(view.getByTestId("target"),{clipboardData:{items:[{type:"image/png",getAsFile:()=>({type:"image/png"})}]}});
 if(change==="unmount")view.unmount();else if(change!=="none")view.rerender(React.createElement(Surface,{next:change}));
 for(const reader of readers)reader.onload?.();
 if(readers.length!==reads||readers.filter(r=>r.aborted).length!==reads-writes||sent.length!==writes)errors.push([change,readers.length,sent.length]);
 view.unmount();
}
assert.deepEqual(errors,[]);
console.log("Ink paste passed",cases.length);
}
