import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
if(!process.env.IFC_PROPERTY_BASELINE)(await import("./ifc-earlier-property-worker-shadow.ts")).register();
test("actual earlier workers query the retained owner and fence revisions",async()=>{
 const g=globalThis as any,oldPost=g.postMessage,oldOn=g.onmessage,messages:any[]=[];
 g.postMessage=(value:unknown)=>messages.push(value);
 try{
  await import(resolve(proto,"edition-worker.ts"));
  const send=async(data:any)=>{messages.length=0;await g.onmessage({data});return messages.filter(row=>row.kind!=="progress").at(-1);};
  for(const edition of ["IFC4","IFC2X3"] as const)for(const variant of ["private","property-shared"]){
   const source=await makeFixture(edition,variant),product=edition==="IFC4"?30n:17n;
   const opened=await send({kind:"open",edition,source:new Blob([source]),preview:false,replay:[]}),revision=opened.state.revision;
   const response=await send({kind:"properties",revision,product,requestId:"q"});
   expect(response.kind).toBe("properties");expect(response.revision).toBe(revision);expect(response.product).toBe(product);
   const row=response.rows.find((row:any)=>row.property===9001n);
   expect(row.value).toEqual({kind:"label",value:"Reference A"});expect(row.editable).toBe(false);
   expect((await send({kind:"properties",revision:"stale",product,requestId:"q"})).kind).toBe("error");
   const exported=await send({kind:"export",revision});expect(await exported.file.text()).toBe(source);
   if(variant==="private"){
    const edit=await send({kind:"edit",revision,edit:{kind:"set",id:9002n,value:"Renamed set"}});expect(edit.kind).toBe("edited");
    expect((await send({kind:"properties",revision,product,requestId:"old"})).kind).toBe("error");
    const latest=await send({kind:"properties",revision:edit.state.revision,product,requestId:"new"});expect(latest.rows.find((row:any)=>row.property===9001n).setName).toBe("Renamed set");
    const undo=await send({kind:"edit",revision:edit.state.revision,edit:{kind:"undo"}});expect(undo.kind).toBe("edited");
    const restored=await send({kind:"properties",revision:undo.state.revision,product,requestId:"undo"});expect(restored.rows.find((row:any)=>row.property===9001n).setName).toBe("Pset_Reference");
    expect(await (await send({kind:"export",revision:undo.state.revision})).file.text()).toBe(source);
   }
  }
 }finally{g.postMessage=oldPost;g.onmessage=oldOn;}
},30000);
