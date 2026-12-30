import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {JSDOM} from "jsdom";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {queryEarlierProperties} from "./ifc-earlier-property-query.ts";
import {createEarlierPropertyPanel} from "./ifc-earlier-property-panel.ts";
const standards=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),html=resolve(standards,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html");
const specs={IFC4:{dir:"4️⃣4/🪆️subsets/✳️any",prefix:"ifc4",reader:"Ifc4GeometryGraph",product:30n},IFC2X3:{dir:"🔖️2x3/🪆️subsets/🧱️base",prefix:"ifc2x3",reader:"Ifc2x3GeometryGraph",product:17n}} as const;
const tick=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
for(const edition of ["IFC4","IFC2X3"] as const)test(`${edition} real decoded query rows drive the ticket panel`,async()=>{
 const spec=specs[edition],io=await import(resolve(standards,spec.dir,"🚪️io/🟦️.ts")),reader=await import(resolve(standards,spec.dir,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),cat=await import(resolve(standards,spec.dir,"🧬️schema/📚️catalog/🟦️.ts")),source=await makeFixture(edition),snapshot=edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),before=structuredClone(snapshot),graph=Object.assign(new reader[spec.reader](edition==="IFC4"?snapshot:snapshot.document),{header:()=>edition==="IFC4"?snapshot.header:snapshot.document.header}),catalog={attributes:cat[spec.prefix+"AttributeDeclarations"],subtype:cat[spec.prefix+"IsSubtype"],selectAccepts:cat[spec.prefix+"SelectAccepts"],resolveType:cat[spec.prefix+"ResolveType"]},dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{
  const edits:any[]=[],commits:any[]=[],port={readProperties(product:bigint,requestId:string,control:any){return queryEarlierProperties(graph,catalog,{product,requestId,revision:"r1"},()=>"r1",control.signal,async()=>{},(work,limit)=>control.progress?.({phase:"query",completed:work,total:limit}));},async editPropertyAtRevision(revision:string,edit:any){edits.push({revision,edit});return {kind:"property" as const,id:edit.property,product:edit.product,set:edit.set,relation:edit.relation,property:edit.property,slot:2,value:edit.value};}};
  const panel=createEarlierPropertyPanel(doc,()=>port,commit=>commits.push(commit),65536),owner={model:{},session:{},selection:{},product:spec.product};panel.update(owner,"en",false);panel.inspect();
  const select=doc.getElementById("property-selector") as HTMLSelectElement;for(let i=0;i<20&&!select.options.length;i++)await tick();
  expect(select.value).toBe("o:9003:9002:9001");const input=doc.getElementById("property-value") as HTMLTextAreaElement;expect(input.value).toBe("Reference A");expect(input.readOnly).toBe(false);
  input.value="New label";input.dispatchEvent(new dom.window.Event("input",{bubbles:true}));(doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await tick();
  expect(edits[0].revision).toBe("r1");expect(edits[0].edit).toEqual({kind:"setPrivateLabel",product:spec.product,relation:9003n,set:9002n,property:9001n,value:"New label"});expect(commits.length).toBe(1);expect(snapshot).toEqual(before);panel.dispose();
 }finally{dom.window.close();}
});
