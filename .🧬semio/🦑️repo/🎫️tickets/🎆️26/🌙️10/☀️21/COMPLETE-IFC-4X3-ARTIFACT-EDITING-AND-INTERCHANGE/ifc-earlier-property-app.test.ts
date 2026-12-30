import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const app=await import("./ifc-earlier-property-app-shadow.ts");
const session=await import("./ifc-earlier-property-session-shadow.ts");
app.register();session.register();
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const sleep=()=>new Promise(r=>setTimeout(r,5));
test("R155 mounted panel fences selection and keeps scalar results read-only",async()=>{
 const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
 for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
 Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
 class FakeWorker{
  static queries:any[]=[];onmessage:any=null;onerror:any=null;onmessageerror:any=null;terminated=false;
  postMessage(data:any){
   const send=(value:any)=>queueMicrotask(()=>this.onmessage?.({data:value}));
   if(data.kind==="detect-ready")send({kind:"detect-ready"});
   else if(data.kind==="detect")send({kind:"detected",edition:"IFC4"});
   else if(data.kind==="open")send({kind:"opened",state:{revision:"0",canUndo:false,canRedo:false},preview:{entities:[{id:30n,typeName:"IFCWALL",name:"A",editable:true,optional:true},{id:17n,typeName:"IFCWALL",name:"B",editable:true,optional:true}],meshes:[],findings:[],limited:false}});
   else if(data.kind==="properties")FakeWorker.queries.push({data,worker:this,handler:this.onmessage});
  }
  terminate(){this.terminated=true;}
 }
 Object.defineProperty(globalThis,"Worker",{configurable:true,writable:true,value:FakeWorker});
 const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error(id);return e as T};
 const wait=async(f:()=>boolean,label:string)=>{for(let i=0;i<200;i++){if(f())return;await sleep();}throw Error("timeout "+label+" "+get("status").textContent);};
 const change=(e:HTMLSelectElement,value:string)=>{e.value=value;e.dispatchEvent(new win.Event("change",{bubbles:true}));};
 try{
  change(get<HTMLSelectElement>("language"),"en");
  const entry=await import(app.path);entry.activateIfcEditor();
  const file=get<HTMLInputElement>("file");Object.defineProperty(file,"files",{configurable:true,value:[new File(["fixture"],"fixture.ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));
  const entity=get<HTMLSelectElement>("entity");await wait(()=>entity.options.length===2,"open");
  change(entity,"30");get<HTMLButtonElement>("inspect-properties").click();await wait(()=>FakeWorker.queries.length===1,"A1");
  change(entity,"17");get<HTMLButtonElement>("inspect-properties").click();await wait(()=>FakeWorker.queries.length===2,"B");
  change(entity,"30");get<HTMLButtonElement>("inspect-properties").click();await wait(()=>FakeWorker.queries.length===3,"A2");
  const result=(q:any,label:string)=>({kind:"properties",requestId:q.data.requestId,revision:q.data.revision,product:q.data.product,truncated:false,rows:[{ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"Pset",name:label,value:{kind:"label",value:"v"},editable:true}]});
  FakeWorker.queries[0].handler({data:result(FakeWorker.queries[0],"stale")});
  FakeWorker.queries[1].handler({data:result(FakeWorker.queries[1],"stale-B")});
  FakeWorker.queries[2].worker.onmessage({data:result(FakeWorker.queries[2],"current")});
  const selector=get<HTMLSelectElement>("property-selector");await wait(()=>selector.options.length===1,"result");
  expect(selector.options[0]!.textContent).toContain("current");expect(selector.options[0]!.textContent).not.toContain("stale");
  expect(get<HTMLButtonElement>("property-apply").disabled).toBe(true);expect(get<HTMLTextAreaElement>("property-value").readOnly).toBe(true);
  expect(entity.value).toBe("30");
  get<HTMLButtonElement>("inspect-properties").click();await wait(()=>FakeWorker.queries.length===4,"cancel query");
  const pending=FakeWorker.queries[3];pending.handler({data:{kind:"progress",phase:"properties",completed:2,total:10}});
  expect(get("property-status").textContent).toContain("2 / 10");
  get<HTMLButtonElement>("earlier-property-cancel").click();await wait(()=>pending.worker.terminated,"cancel worker");
  expect(entity.value).toBe("30");expect(get("property-status").textContent).toContain("cancelled");
 }finally{dom.window.close();}
},10000);
