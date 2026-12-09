import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {packedDocumentV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const readAll=(document:typeof fixture.documents[number])=>{
 const names=document.tables as unknown as Record<string,"value"|"pair">,packed=packedDocumentV1(Buffer.from(document.text),names);
 return {
  scalars:Object.fromEntries(packed.scalars),
  tables:Object.fromEntries(Object.entries(names).map(([name,shape])=>{
   const table=packed.tables[name]!;
   return [name,[...table.rows()].map(([key,first,second])=>shape==="pair"?[key,first,second]:[key,first])];
  }))
 };
};

test("packed tables read the same rows and scalars as Python's json module",()=>{
 const other=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout);
 const mine=fixture.documents.map(readAll);
 expect(mine).toEqual(other);
 expect<unknown>(mine).toEqual(fixture.documents.map(document=>{const value=JSON.parse(document.text);return {scalars:Object.fromEntries(Object.entries(value).filter(([,member])=>member===null||typeof member!=="object")),tables:Object.fromEntries(Object.entries(document.tables).map(([name,shape])=>[name,Object.entries(value[name]).map(([key,row])=>shape==="pair"?[key,...row as unknown[]]:[key,row])]))};}));
});

test("lookups, membership and the map views agree with a Map of the same rows",()=>{
 for(const document of fixture.documents){
  const names=document.tables as unknown as Record<string,"value"|"pair">,packed=packedDocumentV1(Buffer.from(document.text),names),value=JSON.parse(document.text);
  for(const [name,shape] of Object.entries(names)){
   const table=packed.tables[name]!,first=table.column(0),reference=new Map(Object.entries(value[name]).map(([key,row])=>[key,shape==="pair"?(row as unknown[])[0]:row]));
   expect(first.size).toBe(reference.size);
   expect(new Map(first)).toEqual(reference as never);
   for(const [key,expected] of reference){expect(first.has(key)).toBe(true);expect(first.get(key)).toBe(expected as never);}
   for(const missing of ["","nope","a.t","__proto__","constructor"])expect(first.has(missing)).toBe(false);
   expect(first.get("missing")).toBeUndefined();
   expect([...first.keys()]).toEqual([...reference.keys()]);
  }
 }
});

test("a document that is not an object of the declared tables is refused",()=>{
 for(const text of fixture.rejected)expect(()=>packedDocumentV1(Buffer.from(text),{files:"value"}),text).toThrow("invalid-packed-json-table");
});

test("keys with a declared basename are found on the raw bytes",()=>{
 const text=JSON.stringify({entries:Object.fromEntries(fixture.basenames.keys.map(key=>[key,["p","h"]]))}),table=packedDocumentV1(Buffer.from(text),{entries:"pair"}).tables.entries;
 expect(table.keysWithBasename(fixture.basenames.names)).toEqual(fixture.basenames.expected);
 expect(table.hasNull(1)).toBe(false);
});

test("a synthetic snapshot of 200000 files stays inside its declared resident bound and well under the object form",()=>{
 const law=fixture.synthetic,directory=mkdtempSync(join(tmpdir(),"semio-packed-"));
 try{
  const file=join(directory,"manifest.json"),entries:Record<string,[string,string|null]>={};
  for(let index=0;index<law.files;index++)entries[`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/directory${index%977}/sub${index%31}/file-${index}.ts`.padEnd(law.pathBytes,"x")+index]=[`${index}:${1700000000000+index}:${index*7}:f`,index%50===0?null:(index*2654435761).toString(16).padStart(64,"0")];
  writeFileSync(file,JSON.stringify({version:1,open:false,entries}));
  const probe=(mode:string)=>{
   const run=spawnSync(process.execPath,["-e",`
    const {readFileSync}=require("node:fs");
    const {packedDocumentV1}=await import(${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))});
    const before=process.memoryUsage().rss;
    let held,seen=0;
    if(process.env.MODE==="packed"){const bytes=readFileSync(process.env.FILE);held=packedDocumentV1(bytes,{entries:"pair"}).tables.entries.column(1);}
    else{const value=JSON.parse(readFileSync(process.env.FILE,"utf8"));held=new Map();const prints=new Map();for(const path of Object.keys(value.entries)){prints.set(path,value.entries[path][0]);held.set(path,value.entries[path][1]);}}
    for(const hash of held.values())if(hash!==null)seen++;
    console.log(JSON.stringify({megabytes:(process.memoryUsage().rss-before)/1048576,seen,size:held.size}));
   `],{encoding:"utf8",env:{...process.env,MODE:mode,FILE:file}});
   expect(run.status,run.stderr).toBe(0);
   return JSON.parse(run.stdout.trim().split("\n").pop()!) as {megabytes:number;seen:number;size:number};
  };
  const packed=probe("packed"),object=probe("object");if(process.env.SEMIO_SHOW_MEMORY)console.log(JSON.stringify({packed,object}));
  expect(packed.size).toBe(law.files);expect(object.size).toBe(law.files);expect(packed.seen).toBe(object.seen);
  expect(packed.megabytes).toBeLessThan(law.maximumResidentMegabytes);
  expect(object.megabytes/packed.megabytes).toBeGreaterThan(law.minimumShrinkFactor);
 }finally{rmSync(directory,{recursive:true,force:true});}
},120000);
