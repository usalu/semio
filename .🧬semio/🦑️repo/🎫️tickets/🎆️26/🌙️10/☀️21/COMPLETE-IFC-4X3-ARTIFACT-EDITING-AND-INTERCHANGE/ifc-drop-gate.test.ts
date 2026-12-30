import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-drop-gate-cases.json";
import schema from "./ifc-drop-gate.schema.json";
import {resolve} from "node:path";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
let source=await Bun.file(path).text();
if(process.env.IFC_DROP_GATE_OVERLAY==="1")source=(await import("./ifc-drop-gate-overlay.ts")).dropGateSource(source);
const request=source.slice(source.indexOf("function replacementAvailable(") >= 0 ? source.indexOf("function replacementAvailable(") : source.indexOf("function requestReplacement("),source.indexOf("\nfunction publishOpen("));
const drag=source.slice(source.indexOf("const acceptsFileDrop ="),source.indexOf("\nconst draftPageSize ="));
if(!request.includes("function requestReplacement(")||!drag.startsWith("const acceptsFileDrop ="))throw Error("source seams changed");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(request+"\n"+drag);
function harness(row:any){
 const diagnosticDialog={open:row.modal==="diagnostic"},draftChooser={open:row.modal==="draft"},replaceModel={open:row.modal==="replace"},recoveryPanel={isOpen:()=>row.modal==="recovery"};
 const listeners:Record<string,Function>={},dropOverlay={hidden:true},sample={},file={},document={activeElement:null,body:{}},model=undefined,locale="en";
 let opens=0,aborts=0,status=0,requestReplacement:Function;
 const operation=row.operation==="none"?undefined:{kind:row.operation,controller:{abort(){aborts++;}}};
 const openSource=()=>{opens++;},openFile=()=>requestReplacement(()=>Promise.resolve(undefined),sample),setStatus=()=>{status++;};
 class HTMLElement {}
 const window={addEventListener:(name:string,fn:Function)=>{listeners[name]=fn;}};
 const fn=new Function("diagnosticDialog","draftChooser","replaceModel","recoveryPanel","window","dropOverlay","sample","file","document","model","locale","operation","openSource","openFile","setStatus","HTMLElement",js+"; return {requestReplacement};");
 const result=fn(diagnosticDialog,draftChooser,replaceModel,recoveryPanel,window,dropOverlay,sample,file,document,model,locale,operation,openSource,openFile,setStatus,HTMLElement);
 requestReplacement=result.requestReplacement;
 return { ...result,listeners,dropOverlay,diagnosticDialog,draftChooser,replaceModel,get opens(){return opens;},get aborts(){return aborts;},get status(){return status;}};
}
test("neutral cases satisfy strict schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:true})).toBe(false);});
for(const row of cases.cases)test(row.id,()=>{const h=harness(row);let prevented=0;const dataTransfer:any={types:["Files"],files:[{}],dropEffect:""};const e={dataTransfer,preventDefault(){prevented++;}};h.listeners.dragover(e);expect(dataTransfer.dropEffect).toBe(row.allowed?"copy":"none");expect(h.dropOverlay.hidden).toBe(!row.allowed);h.listeners.drop(e);expect(prevented).toBe(2);expect(h.opens).toBe(row.allowed?1:0);expect(h.aborts).toBe(row.operation==="opening"&&row.allowed?1:0);expect(h.dropOverlay.hidden).toBe(true);});
test("closing a blocking chooser permits the next drop",()=>{const h=harness({modal:"draft",operation:"none"});const dataTransfer={types:["Files"],files:[{}],dropEffect:""};const e={dataTransfer,preventDefault(){}};h.listeners.drop(e);expect(h.opens).toBe(0);h.draftChooser.open=false;h.listeners.dragover(e);expect(dataTransfer.dropEffect).toBe("copy");h.listeners.drop(e);expect(h.opens).toBe(1);});
test("cancelled drag removes the indicator without opening",()=>{const h=harness({modal:"none",operation:"none"});h.listeners.dragover({dataTransfer:{types:["Files"]},preventDefault(){}});expect(h.dropOverlay.hidden).toBe(false);h.listeners.dragend();expect(h.dropOverlay.hidden).toBe(true);expect(h.opens).toBe(0);});
test("multiple files still report the existing error",()=>{const h=harness({modal:"none",operation:"none"});h.listeners.drop({dataTransfer:{files:[{},{}]},preventDefault(){}});expect(h.status).toBe(1);expect(h.opens).toBe(0);});
