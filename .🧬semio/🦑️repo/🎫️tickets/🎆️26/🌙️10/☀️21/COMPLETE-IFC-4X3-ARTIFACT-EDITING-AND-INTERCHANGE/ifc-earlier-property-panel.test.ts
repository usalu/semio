import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {JSDOM} from "jsdom";
import Ajv from "ajv/dist/2020";
import fixture from "./ifc-earlier-property-panel-cases.json";
import schema from "./ifc-earlier-property-panel.schema.json";
const htmlPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html");
const turn=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
function deferred(){let resolve!:(x:any)=>void,reject!:(x:any)=>void;const promise=new Promise<any>((a,b)=>{resolve=a;reject=b;});return {promise,resolve,reject};}
const rows=fixture.rows.map(row=>({...row,ownership:{kind:"occurrence" as const,relation:BigInt(row.ownership.relation)},set:BigInt(row.set),property:BigInt(row.property)}));
test("property-panel vectors are language-neutral and closed",()=>expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true));
test("proposed response schema accepts values and refuses editable unset",async()=>{
 const wire=(await import("./ifc-earlier-property-panel-wire.schema.json")).default,validate=new Ajv({strict:true}).compile(wire);
 const response={kind:"properties",requestId:"1",revision:fixture.revision,product:fixture.productA,rows:fixture.rows,truncated:false};
 expect(validate(response)).toBe(true);expect(validate({...response,rows:[{...fixture.rows[2],editable:true}]})).toBe(false);expect(validate({...response,truncated:true})).toBe(false);
});
test("mocked session fences A-B-A, localizes read-only values and preserves keyboard selection",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts");
 const dom=new JSDOM(await readFile(htmlPath,"utf8"));const doc=dom.window.document;
 try {
  const queries:any[]=[],edits:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();queries.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(revision:string,edit:any,control:any){const d=deferred();edits.push({revision,edit,control,...d});return d.promise;}};
  const model={},session={},commits:any[]=[];const panel=createEarlierPropertyPanel(doc,()=>port,commit=>commits.push(commit),256);
  const a1={model,session,selection:{},product:BigInt(fixture.productA)},b={model,session,selection:{},product:BigInt(fixture.productB)},a2={model,session,selection:{},product:BigInt(fixture.productA)};
  panel.update(a1,"en",false);panel.inspect();await turn();panel.update(b,"en",false);panel.inspect();await turn();panel.update(a2,"en",false);panel.inspect();await turn();
  expect(queries.map(q=>q.product)).toEqual([a1.product,b.product,a2.product]);expect(queries[0].control.signal.aborted).toBe(true);expect(queries[1].control.signal.aborted).toBe(true);
  const response=(q:any,items=rows)=>({kind:"properties",requestId:q.requestId,revision:fixture.revision,product:q.product,rows:items,truncated:false});
  queries[0].control.progress({phase:"query",completed:999,total:1000});
  queries[0].resolve(response(queries[0]));queries[1].resolve(response(queries[1]));await turn();
  expect(doc.getElementById("property-status")!.textContent).not.toContain("999");
  const select=doc.getElementById("property-selector") as HTMLSelectElement,value=doc.getElementById("property-value") as HTMLTextAreaElement,apply=doc.getElementById("property-apply") as HTMLButtonElement,status=doc.getElementById("property-status")!;
  expect(select.options.length).toBe(0);queries[2].resolve(response(queries[2]));await turn();expect(select.options.length).toBe(4);expect(select.options[1]!.textContent).toContain("Read-only");
  select.value="o:102:22:23";select.dispatchEvent(new dom.window.Event("change",{bubbles:true}));select.focus();expect(value.readOnly).toBe(true);expect(apply.disabled).toBe(true);expect(status.textContent).toContain("Read-only");
  panel.update(a2,"de",false);expect(select.value).toBe("o:102:22:23");expect(doc.activeElement).toBe(select);expect(status.textContent).toContain("Schreibgeschützt");
  (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));expect(edits.length).toBe(0);
  select.value="o:101:20:21";select.dispatchEvent(new dom.window.Event("change",{bubbles:true}));expect(value.readOnly).toBe(false);value.value=fixture.newValue;value.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
  (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));
  await turn();expect(edits.length).toBe(1);expect(edits[0].revision).toBe(fixture.revision);expect(edits[0].edit).toEqual({kind:"setPrivateLabel",product:a2.product,relation:101n,set:20n,property:21n,value:fixture.newValue});
  panel.update(b,"de",false);edits[0].resolve({kind:"property",id:21n,product:16n,relation:101n,set:20n,property:21n,slot:2,value:fixture.newValue});await turn();expect(commits.length).toBe(0);expect(select.options.length).toBe(0);panel.dispose();
 }finally{dom.window.close();}
});
test("truncated and forged editable-unset responses refuse without edit",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts");const dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();calls.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(){throw Error("must not edit");}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},256),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);
  panel.inspect();await turn();calls[0].resolve({kind:"properties",requestId:calls[0].requestId,revision:"r",product:16n,rows,truncated:true});await turn();expect(doc.getElementById("property-status")!.textContent).toContain("unavailable");
  panel.inspect();await turn();calls[1].resolve({kind:"properties",requestId:calls[1].requestId,revision:"r",product:16n,rows:[{...rows[2],editable:true}],truncated:false});await turn();expect(doc.getElementById("property-status")!.textContent).toContain("unavailable");expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);panel.dispose();
 }finally{dom.window.close();}
});

test("acknowledged edits retain exact revision and invalidate the displayed capability",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{
  const queries:any[]=[],edits:any[]=[],commits:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();queries.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(revision:string,edit:any,control:any){const d=deferred();edits.push({revision,edit,control,...d});return d.promise;}};
  const panel=createEarlierPropertyPanel(doc,()=>port,commit=>commits.push(commit),256),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
  queries[0].resolve({kind:"properties",requestId:queries[0].requestId,revision:"r1",product:16n,rows:[rows[0]],truncated:false});await turn();
  const input=doc.getElementById("property-value") as HTMLTextAreaElement;input.value="Changed";input.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
  (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();expect(edits[0].revision).toBe("r1");
  const change={kind:"property",id:21n,product:16n,relation:101n,set:20n,property:21n,slot:2,value:"Changed"};edits[0].resolve(change);await turn();
  expect(commits.length).toBe(1);expect(commits[0].change).toEqual(change);expect(commits[0].owner.session).toBe(owner.session);expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);expect(doc.getElementById("property-status")!.textContent).toContain("Inspect again");panel.dispose();
 }finally{dom.window.close();}
});
test("selection invalidation before dispatch prevents a stale request",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{let calls=0;const port={readProperties(){calls++;return Promise.reject(Error("unexpected"));},editPropertyAtRevision(){throw Error("unexpected");}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},256),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();panel.invalidate();await turn();expect(calls).toBe(0);panel.dispose();}finally{dom.window.close();}
});

test("explicit cancellation ignores the late reply and keeps the editor unavailable",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();calls.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(){throw Error("unexpected");}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},256),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
  const cancel=doc.getElementById("earlier-property-cancel") as HTMLButtonElement;expect(cancel.hidden).toBe(false);cancel.focus();cancel.click();expect(doc.activeElement).toBe(doc.getElementById("inspect-properties"));expect(calls[0].control.signal.aborted).toBe(true);
  calls[0].resolve({kind:"properties",requestId:calls[0].requestId,revision:"r",product:16n,rows,truncated:false});await turn();expect((doc.getElementById("property-selector") as HTMLSelectElement).options.length).toBe(0);expect(doc.getElementById("property-status")!.textContent).toContain("cancelled");panel.dispose();
 }finally{dom.window.close();}
});

test("large result validation yields, reports progress and cancels",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();calls.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(){throw Error("unexpected");}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},1000),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
  const many=Array.from({length:600},(_,index)=>({...rows[0],property:BigInt(index+1)}));calls[0].resolve({kind:"properties",requestId:calls[0].requestId,revision:"r",product:16n,rows:many,truncated:false});await turn();
  expect(doc.getElementById("property-status")!.textContent).toContain("256 / 600");(doc.getElementById("earlier-property-cancel") as HTMLButtonElement).click();await turn();await turn();
  expect((doc.getElementById("property-selector") as HTMLSelectElement).options.length).toBe(0);expect(doc.getElementById("property-status")!.textContent).toContain("cancelled");panel.dispose();
 }finally{dom.window.close();}
});

test("revision is captured before a yielding row scan",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[],edits:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();calls.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(revision:string,edit:any,control:any){const d=deferred();edits.push({revision,edit,control,...d});return d.promise;}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},1000),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
  const many=Array.from({length:600},(_,index)=>({...rows[0],property:BigInt(index+1)}));const response={kind:"properties",requestId:calls[0].requestId,revision:"r1",product:16n,rows:many,truncated:false};calls[0].resolve(response);await turn();response.revision="r2";await turn();await turn();await turn();
  const input=doc.getElementById("property-value") as HTMLTextAreaElement;input.value="x";input.dispatchEvent(new dom.window.Event("input",{bubbles:true}));(doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();expect(edits[0].revision).toBe("r1");panel.dispose();
 }finally{dom.window.close();}
});

test("inactive panel leaves IFC4.3 controls and submission untouched",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const panel=createEarlierPropertyPanel(doc,()=>undefined,()=>{},256),select=doc.getElementById("property-selector") as HTMLSelectElement,input=doc.getElementById("property-value") as HTMLTextAreaElement,form=doc.getElementById("property-form") as HTMLFormElement;
  const option=doc.createElement("option");option.value="legacy";option.textContent="Legacy property";select.append(option);input.value="unchanged";form.hidden=false;panel.update(undefined,"en",false);
  select.dispatchEvent(new dom.window.Event("change",{bubbles:true}));input.dispatchEvent(new dom.window.Event("input",{bubbles:true}));const submit=new dom.window.Event("submit",{bubbles:true,cancelable:true});form.dispatchEvent(submit);
  expect(select.value).toBe("legacy");expect(input.value).toBe("unchanged");expect(form.hidden).toBe(false);expect(submit.defaultPrevented).toBe(false);panel.dispose();
 }finally{dom.window.close();}
});

test("type-owned scalar is visible but never editable",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[];const port={readProperties(product:bigint,requestId:string,control:any){const d=deferred();calls.push({product,requestId,control,...d});return d.promise;},editPropertyAtRevision(){throw Error("unexpected");}};const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},256),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
  const typeRow={ownership:{kind:"type",type:44n,viaRelation:45n},set:22n,property:23n,setName:"Type set",name:"Count",value:{kind:"scalar",type:"IFCINTEGER",value:"1234567890123456789"},editable:false};
  calls[0].resolve({kind:"properties",requestId:calls[0].requestId,revision:"r",product:16n,rows:[typeRow],truncated:false});await turn();
  expect((doc.getElementById("property-value") as HTMLTextAreaElement).value).toBe("1234567890123456789");expect((doc.getElementById("property-value") as HTMLTextAreaElement).readOnly).toBe(true);expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);panel.dispose();
 }finally{dom.window.close();}
});

test("read-only integration never offers mutation for editable proof rows",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{let edits=0;const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r",product,rows:[rows[0]],truncated:false});},editPropertyAtRevision(){edits++;throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},256,false),owner={model:{},session:{},selection:{},product:16n};panel.update(owner,"en",false);panel.inspect();await turn();
 expect((doc.getElementById("property-value") as HTMLTextAreaElement).readOnly).toBe(true);
 expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);
 expect(doc.getElementById("property-status")!.textContent).toContain("Read-only");
 (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();expect(edits).toBe(0);panel.dispose();
 }finally{dom.window.close();}
});

test("budget refusal is localized and distinct from an empty result",async()=>{
 const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts"),dom=new JSDOM(await readFile(htmlPath,"utf8")),doc=dom.window.document;
 try{const port={readProperties(){return Promise.reject(Error("ifc.properties.limit"));},editPropertyAtRevision(){throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096,false),owner={model:{},session:{},selection:{},product:16n};
 panel.update(owner,"en",false);panel.inspect();await turn();expect(doc.getElementById("property-status")!.textContent).toContain("limit");
 panel.update(owner,"de",false);expect(doc.getElementById("property-status")!.textContent).toContain("Grenze");panel.dispose();
 }finally{dom.window.close();}
});
