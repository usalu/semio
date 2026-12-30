import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-long-name-cases.json";
import schema from "./ifc-earlier-long-name.schema.json";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("LongName neutral cases are closed",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("spatial LongName shares history and exact source",async()=>{
 const messages:any[]=[],g=globalThis as any,previousPost=g.postMessage,previousOn=g.onmessage;g.postMessage=(m:unknown)=>messages.push(m);
 try{
  const {readEditionDraftCommands}=await import(resolve(base,"draft-replay.ts"));
  expect(readEditionDraftCommands([{kind:"setLongName",id:1n,value:null}])).toEqual([{kind:"setLongName",id:1n,value:null}]);
  expect(()=>readEditionDraftCommands([{kind:"setLongName",id:0n,value:"x"}])).toThrow();
  await import(resolve(base,"edition-worker.ts"));
  async function send(data:any,kind:string){messages.length=0;await g.onmessage({data});const r=messages.find(x=>x.kind===kind);if(!r)throw Error("expected "+kind+" got "+messages.map(x=>x.kind).join(","));return r;}
  for(const row of cases.fixtures){
   const source=await readFile(row.fixture,"utf8"),original=new Blob([source]),id=BigInt(row.entityId);expect(source.split(row.beforeLine).length).toBe(2);
   const open=()=>send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
   const opened=await open();expect(opened.preview.entities.find((e:any)=>e.id===id).longNameEditable).toBe(true);let rev=opened.state.revision;
   const change=async(edit:any)=>{const r=await send({kind:"edit",revision:rev,edit},"edited");rev=r.state.revision;return r;};
   const save=async()=>Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer());
   const edit={kind:"setLongName",id,value:row.value};expect((await change(edit)).change.field).toBe("longName");
   const expected=Buffer.from(source.replace(row.beforeLine,row.afterLine)),actual=await save();expect(actual).toEqual(expected);
   await writeFile(resolve(import.meta.dirname,"🗑️generated",`ifc-earlier-long-name-${row.edition}.ifc`),actual);
   await send({kind:"edit",revision:opened.state.revision,edit},"error");
   const changedLine=row.afterLine,token="'R\\X2\\00E4\\X0\\um 42'",cleared=Buffer.from(source.replace(row.beforeLine,changedLine.replace(token,"$")));
   await change({kind:"setLongName",id,value:null});expect(await save()).toEqual(cleared);
   await change({kind:"undo"});expect(await save()).toEqual(expected);await change({kind:"undo"});expect(await save()).toEqual(Buffer.from(source));
   await change({kind:"redo"});expect(await save()).toEqual(expected);
   const replay=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[edit]},"opened");expect(replay.preview.entities.find((e:any)=>e.id===id).longName).toBe(row.value);rev=replay.state.revision;
   for(const value of ["bad\ud800","x".repeat(32768),...(row.edition==="IFC4"?["x".repeat(256)]:[])]){await send({kind:"edit",revision:rev,edit:{kind:"setLongName",id,value}},"error");expect(await save()).toEqual(expected);}
   await change({kind:"setLongName",id,value:"x".repeat(row.edition==="IFC4"?255:256)});
   if(row.edition==="IFC2X3"){await change({kind:"setLongName",id,value:"x".repeat(32767)});await send({kind:"edit",revision:rev,edit:{kind:"setLongName",id,value:"'".repeat(16384)}},"error");}
   const fresh=await open();rev=fresh.state.revision;
   await send({kind:"edit",revision:rev,edit:{kind:"setLongName",id:row.edition==="IFC4"?30n:44n,value:"forbidden"}},"error");expect(await save()).toEqual(Buffer.from(source));
   const commands=[{kind:"set",id,value:"Renamed"},{kind:"setDescription",id,value:"Description"},edit];
   for(const command of commands)await change(command);
   const mixed=await save();for(let i=0;i<3;i++)await change({kind:"undo"});expect(await save()).toEqual(Buffer.from(source));for(let i=0;i<3;i++)await change({kind:"redo"});expect(await save()).toEqual(mixed);
   const recovered=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:readEditionDraftCommands(commands)},"opened");const selected=recovered.preview.entities.find((e:any)=>e.id===id);expect([selected.name,selected.description,selected.longName]).toEqual(["Renamed","Description",row.value]);
  }
 }finally{g.postMessage=previousPost;g.onmessage=previousOn;}
});
for(const row of cases.fixtures)test(`${row.edition} complex spatial occurrence is refused at the owner`,async()=>{
 const standards=resolve(base,"../../../.."),suffix=row.edition==="IFC4"?"4️⃣4/🪆️subsets/✳️any":"🔖️2x3/🪆️subsets/🧱️base";
 const io=await import(resolve(standards,suffix,"🚪️io/🟦️.ts"));
 const module=await import(resolve(standards,suffix,"🚪️io",row.edition==="IFC4"?"name-owner.ts":"🪟️details/name-owner.ts"));
 const source=await readFile(row.fixture,"utf8"),model=row.edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),id=BigInt(row.entityId);
 if(row.edition==="IFC4"){const entity=model.entities.find((e:any)=>e.id===id);entity.complex=[{name:entity.name,args:[]}];}
 else {const instance=model.document.instances.find((e:any)=>e.id===id);instance.entities.push(structuredClone(instance.entities[0]));}
 const owner=row.edition==="IFC4"?new module.Ifc4NameOwner(model):new module.Ifc2x3NameOwner(model),revision=owner.revision;
 expect(()=>owner.setLongName(revision,id,"forbidden")).toThrow();expect(owner.revision).toBe(revision);
});
