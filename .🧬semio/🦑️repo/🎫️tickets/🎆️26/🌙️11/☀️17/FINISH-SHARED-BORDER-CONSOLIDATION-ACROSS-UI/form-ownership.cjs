const fs=require("node:fs"),path=require("node:path"),ts=require("typescript"),assert=require("node:assert/strict");
const {window}=new (require("jsdom").JSDOM)("<!doctype html><body></body>");
Object.assign(globalThis,{window,document:window.document,Node:window.Node,HTMLElement:window.HTMLElement,Element:window.Element,IS_REACT_ACT_ENVIRONMENT:true});
const [file,pv,route,draft,spawn,args,fixture,panel]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/ownership.test.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🪟️sources/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/📝️command-drafts/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts", "🧰️framework/🔨️modules/🧩️action-argument-resolution/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/owners.json", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts"].map(f=>path.resolve(f));
const tests=[],ports={react:require("react"),"@testing-library/react":require("@testing-library/react"),"@semio-tech/ui-layout":{},"vitest":{describe:(name,run)=>run(),it:(name,run)=>tests.push({name,run}),expect:v=>({toBe:w=>assert.equal(v,w)})}};
function load(p){
 if(p in ports)return ports[p];
 if(p.endsWith(".json"))return {default:JSON.parse(fs.readFileSync(p,"utf8"))};
 if(p.includes("react-port"))return ports.react;
 if(p.includes("replay-refusal"))return {};
 if(!fs.existsSync(p))return {};
 const api=ports[p]={};
 const js=ts.transpileModule(fs.readFileSync(p,"utf8"),{fileName:p,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 Function("require","exports",js)(key=>load(key.startsWith(".")?path.resolve(path.dirname(p),key):key),api);
 return api;
}
ports["@semio-tech/framework"]=load(args);
load(file);
(async()=>{
 for(const t of tests){
  try{await t.run();console.log("Passed",t.name)}
  catch(e){process.exitCode=1;console.log("Failed",t.name,e.message.slice(0,200))}
  finally{ports["@testing-library/react"].cleanup()}
 }
})();
