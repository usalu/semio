import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-tag-cases.json";
import schema from "./ifc-earlier-tag.schema.json";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("Tag neutral cases have a closed shape",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("earlier occurrence Tag shares worker history and exact source",async()=>{
 const messages:any[]=[],g=globalThis as any,previousPost=g.postMessage,previousOn=g.onmessage;g.postMessage=(m:unknown)=>messages.push(m);
 try{
  await import(resolve(base,"edition-worker.ts"));
  async function send(data:any,kind:string){messages.length=0;await g.onmessage({data});const r=messages.find(x=>x.kind===kind);if(!r)throw Error("expected "+kind+" got "+messages.map(x=>x.kind).join(","));return r;}
  for(const row of cases.fixtures){
   const source=await readFile(row.fixture,"utf8"),original=new Blob([source]),id=BigInt(row.entityId);expect(source.split(row.beforeLine).length).toBe(2);
   const opened=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
   expect(opened.preview.entities.find((e:any)=>e.id===id).tagEditable).toBe(true);let rev=opened.state.revision;
   const edit={kind:"setTag",id,value:row.value};
   let result=await send({kind:"edit",revision:rev,edit},"edited");expect(result.change.field).toBe("tag");rev=result.state.revision;
   const save=async()=>Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer());
   const expected=Buffer.from(source.replace(row.beforeLine,row.afterLine)),actual=await save();expect(actual).toEqual(expected);
   await writeFile(resolve(import.meta.dirname,"🗑️generated",`ifc-earlier-tag-${row.edition}.ifc`),actual);
   await send({kind:"edit",revision:opened.state.revision,edit},"error");
   result=await send({kind:"edit",revision:rev,edit:{kind:"setTag",id,value:null}},"edited");rev=result.state.revision;expect(await save()).toEqual(Buffer.from(source));
   result=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=result.state.revision;expect(await save()).toEqual(expected);
   result=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=result.state.revision;expect(await save()).toEqual(Buffer.from(source));
   for(let i=0;i<2;i++){result=await send({kind:"edit",revision:rev,edit:{kind:"redo"}},"edited");rev=result.state.revision;}
   expect(await save()).toEqual(Buffer.from(source));
   const replay=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[edit]},"opened");expect(replay.preview.entities.find((e:any)=>e.id===id).tag).toBe(row.value);rev=replay.state.revision;
   for(const value of ["bad\ud800","x".repeat(32768),...(row.edition==="IFC4"?["x".repeat(256)]:[])]){await send({kind:"edit",revision:rev,edit:{kind:"setTag",id,value}},"error");expect(await save()).toEqual(expected);}
   const limit="x".repeat(row.edition==="IFC4"?255:256);result=await send({kind:"edit",revision:rev,edit:{kind:"setTag",id,value:limit}},"edited");rev=result.state.revision;
   if(row.edition==="IFC2X3")for(const value of ["x".repeat(32767),"'".repeat(16383)+"x"]){result=await send({kind:"edit",revision:rev,edit:{kind:"setTag",id,value}},"edited");rev=result.state.revision;}
   if(row.edition==="IFC2X3")await send({kind:"edit",revision:rev,edit:{kind:"setTag",id,value:"'".repeat(16384)}},"error");
   const fresh=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");rev=fresh.state.revision;
   expect(fresh.preview.entities.find((e:any)=>e.id===1n)?.tagEditable).not.toBe(true);
   await send({kind:"edit",revision:rev,edit:{kind:"setTag",id:1n,value:"forbidden"}},"error");expect(await save()).toEqual(Buffer.from(source));
   const commands=[{kind:"set",id,value:"Renamed"},{kind:"setDescription",id,value:"Description"},edit];
   for(const command of commands){result=await send({kind:"edit",revision:rev,edit:command},"edited");rev=result.state.revision;}
   const renamed=row.edition==="IFC4"?"NOTDEFINED":"Placed Wall";
   const mixedLine=row.afterLine.replace("'"+renamed+"'","'Renamed'").replace("'Renamed',$,","'Renamed','Description',");
   const mixed=Buffer.from(source.replace(row.beforeLine,mixedLine));expect(await save()).toEqual(mixed);
   for(let i=0;i<3;i++){result=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=result.state.revision;}expect(await save()).toEqual(Buffer.from(source));
   for(let i=0;i<3;i++){result=await send({kind:"edit",revision:rev,edit:{kind:"redo"}},"edited");rev=result.state.revision;}expect(await save()).toEqual(mixed);
   const recovered=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:commands},"opened");
   const selected=recovered.preview.entities.find((e:any)=>e.id===id);expect([selected.name,selected.description,selected.tag]).toEqual(["Renamed","Description",row.value]);
   if(row.edition==="IFC4")for(const line of ["#30= IFCPROXY('1csV6umSb0px7vDxobGEN_',#3054,'NOTDEFINED',$,$,#32,#29,.PRODUCT.,$);","#30= IFCWALLTYPE('1csV6umSb0px7vDxobGEN_',#3054,'NOTDEFINED',$,$,$,$,$,$,.NOTDEFINED.);"]){
    const altered=source.replace(row.beforeLine,line),blob=new Blob([altered]);
    const out=await send({kind:"open",edition:row.edition,source:blob,preview:true,replay:[]},"opened");
    expect(out.preview.entities.find((e:any)=>e.id===id)?.tagEditable).not.toBe(true);
    await send({kind:"edit",revision:out.state.revision,edit},"error");
   }
  }
 }finally{g.postMessage=previousPost;g.onmessage=previousOn;}
});

for(const row of cases.fixtures)test(`${row.edition} complex occurrence is refused at the owner`,async()=>{
 const standards=resolve(base,"../../../.."),suffix=row.edition==="IFC4"?"4️⃣4/🪆️subsets/✳️any":"🔖️2x3/🪆️subsets/🧱️base";
 const io=await import(resolve(standards,suffix,"🚪️io/🟦️.ts"));
 const module=await import(resolve(standards,suffix,"🚪️io",row.edition==="IFC4"?"name-owner.ts":"🪟️details/name-owner.ts"));
 const source=await readFile(row.fixture,"utf8"),model=row.edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),id=BigInt(row.entityId);
 if(row.edition==="IFC4"){const entity=model.entities.find((e:any)=>e.id===id);entity.complex=[{name:entity.name,args:[]}];}
 else {const instance=model.document.instances.find((e:any)=>e.id===id);instance.entities.push(structuredClone(instance.entities[0]));}
 const owner=row.edition==="IFC4"?new module.Ifc4NameOwner(model):new module.Ifc2x3NameOwner(model),revision=owner.revision;
 expect(()=>owner.setTag(revision,id,"forbidden")).toThrow();expect(owner.revision).toBe(revision);
});
