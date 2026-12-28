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
const nav=source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧭️navigation/🟦️.ts");
const pan=nav.slice(nav.indexOf("let space"),nav.indexOf("/**",nav.indexOf("export function canvasSpaceHeldV1")));
const fit=nav.slice(nav.indexOf("export function canvasFitKeyScopeV1"),nav.indexOf("/**",nav.indexOf("export function canvasFitKeyScopeV1")));
Object.assign(globalThis,load(pan+"\n"+fit));
const windows=JSON.parse(source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/windows.json"));
const test=source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️keyboard-cursor/🟦️.ts");
const code=test.slice(test.indexOf('describe("canvas keyboard ownership"'),test.indexOf('it("reads the same gesture'));
Object.assign(globalThis,{windows,describe:(_,run)=>run(),it:{each:rows=>(_,run)=>rows.forEach(row=>{run(row);console.log("Passed",row.target,row.owner)})},expect:a=>({toBe:b=>assert.equal(a,b)})});
Function(ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText)();
