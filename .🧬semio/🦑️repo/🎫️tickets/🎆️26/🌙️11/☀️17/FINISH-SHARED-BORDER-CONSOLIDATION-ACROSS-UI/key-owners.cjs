const ts=require("typescript"),fs=require("fs"),assert=require("node:assert/strict");
const [watchFile,scopeFile,casesFile]=process.argv.slice(2);
const {window}=new (require("jsdom").JSDOM)("<!doctype html><body></body>");
Object.assign(globalThis,{window,document:window.document,Node:window.Node,Element:window.Element,HTMLElement:window.HTMLElement});
const testing=require("@testing-library/dom");
const load=src=>{
 const out={};
 new Function("exports",ts.transpileModule(src,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText)(out);
 return out;
};
if(fs.existsSync(scopeFile))Object.assign(globalThis,load(fs.readFileSync(scopeFile,"utf8")));
const src=fs.readFileSync(watchFile,"utf8");
const {watchWorldMarqueeAbort}=load(src.slice(src.indexOf("export function watchWorldMarqueeAbort"),src.indexOf("export function swallowWorldMarqueeRelease")));
const cases=JSON.parse(fs.readFileSync(casesFile));
for(const test of cases){
 const calls=[],dispose=[];
 const targets={window};
 for(const id of ["left","right"]){
  const host=document.createElement("section");
  host.id=id;
  host.dataset.slot="window";
  host.dataset.active=String(test.active===id);
  host.innerHTML='<div tabindex="0"></div><input><aside role="dialog"><button></button></aside>';
  document.body.append(host);
  targets[id]=host.firstChild;
  if(id==="left"){targets.field=host.querySelector("input");targets.dialog=host.querySelector("button")}
  dispose.push(watchWorldMarqueeAbort(host.firstChild,()=>calls.push(id)));
 }
 assert.equal(editorTargetWindowId(targets[test.target]),test.target==="window"?null:["field","dialog"].includes(test.target)?"left":test.target);
 const event=testing.createEvent.keyDown(targets[test.target],{key:"Escape",isComposing:test.composing});
 if(test.handled)event.preventDefault();
 testing.fireEvent(targets[test.target],event);
 assert.deepEqual(calls,test.aborts,test.target);
 dispose.forEach(run=>run());
 document.body.replaceChildren();
}
console.log("Passed",cases.length,"two-window gesture ownership cases");
