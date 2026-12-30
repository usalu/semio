import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-project-long-name-cases.json";
import schema from "./ifc-project-long-name.schema.json";
import spatial from "./ifc-earlier-long-name-cases.json";

const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("Project LongName neutral inputs conform to their schema",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("Project LongName uses the same revision, draft replay and exact export",async()=>{
 const owner=globalThis as any;
 const previousPost=owner.postMessage,previousOn=owner.onmessage;
 const messages:any[]=[];
 owner.postMessage=(message:unknown)=>messages.push(message);
 try {
  await import(resolve(proto,"edition-worker.ts"));
  const send=async(data:unknown,kind:string)=>{
   messages.length=0;
   await owner.onmessage({data});
   const result=messages.find(x=>x.kind===kind);
   expect(result,JSON.stringify(messages.at(-1),(_,v)=>typeof v==="bigint"?String(v):v)).toBeDefined();
   return result;
  };
  for (const row of cases) {
   const fixture=spatial.fixtures.find(x=>x.edition===row.edition)!.fixture;
   const source=await readFile(fixture,"utf8");
   const original=new Blob([source]);
   const id=BigInt(row.id);
   const other=BigInt(row.foreign);
   expect(source.split(row.before)).toHaveLength(2);
   const open=async(replay:unknown[]=[])=>send({kind:"open",edition:row.edition,source:original,preview:true,replay},"opened");
   const opened=await open();
   const selected=opened.preview.entities.find((e:any)=>e.id===id);
   expect(selected.typeName).toBe("IFCPROJECT");
   expect(opened.preview.entities.find((e:any)=>e.id===other)?.longNameEditable).not.toBe(true);
   expect(selected.longNameEditable).toBe(true);
   expect(selected.longName).toBeUndefined();
   let rev=opened.state.revision;
   const edit={kind:"setLongName",id,value:row.value};
   const accept=async(command:unknown)=>{
    const edited=await send({kind:"edit",revision:rev,edit:command},"edited");
    rev=edited.state.revision;
    return edited.change;
   };
   const save=async()=>Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer());
   const target=Buffer.from(source.replace(row.before,row.after));
   const initial=Buffer.from(source);
   await send({kind:"edit",revision:rev,edit:{...edit,id:other}},"error");
   expect(await accept(edit)).toEqual({id,value:row.value,field:"longName"});
   const actual=await save();
   expect(actual).toEqual(target);
   await writeFile(resolve(import.meta.dirname,"🗑️generated","ifc-project-long-name-"+row.edition+".ifc"),actual);
   await send({kind:"edit",revision:opened.state.revision,edit:{...edit,value:null}},"error");
   await accept({...edit,value:null});expect(await save()).toEqual(initial);
   await accept({kind:"undo"});expect(await save()).toEqual(target);
   await accept({kind:"undo"});expect(await save()).toEqual(initial);
   await accept({kind:"redo"});expect(await save()).toEqual(target);
   const resumed=await open([edit]);rev=resumed.state.revision;
   expect(resumed.preview.entities.find((e:any)=>e.id===id).longName).toBe(row.value);
   expect(await save()).toEqual(target);
  }
 } finally {owner.postMessage=previousPost;owner.onmessage=previousOn;}
});
