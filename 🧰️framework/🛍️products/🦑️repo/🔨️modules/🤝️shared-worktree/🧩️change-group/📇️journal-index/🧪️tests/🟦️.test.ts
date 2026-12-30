/** 🧪️ The journal index: the horizon of the first read, tails only afterwards, torn and replaced segments, and what makes it incomplete. The Python oracle plays the same vectors.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,renameSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {journalIndexV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import vectors from "./🧫️fixtures/📇️index.json";

type Row=readonly [number,string,string,string,string|null,string|null];
type Write=Readonly<{file:string;lines:Row[];torn?:Row;raw?:string;finish?:boolean;replace?:boolean;truncate?:boolean;ageMs?:number}>;

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"journal-index-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hex=(letter:string|null):string|null=>letter===null?null:letter.repeat(64);
const hlc=(offset:number,origin:string):string=>`${vectors.nowMs+offset}-000000-${origin}`;
const line=([offset,origin,operation,path,sha,base]:Row):string=>JSON.stringify(operation==="put"
 ?{version:1,hlc:hlc(offset,origin),operation,path,sha256:hex(sha),bytes:1,executable:false,kind:"file",base:hex(base)}
 :{version:1,hlc:hlc(offset,origin),operation,path,base:hex(base)});
const apply=(origins:string,write:Write,step:number):void=>{
 const file=join(origins,write.file),text=(write.raw??"")+write.lines.map(row=>`${line(row)}\n`).join(""),torn=write.torn?line(write.torn).slice(0,40):"";
 mkdirSync(dirname(file),{recursive:true});
 if(write.replace){writeFileSync(`${file}.tmp`,text);renameSync(`${file}.tmp`,file);}
 else if(write.truncate)truncateSync(file,0);
 else if(write.finish)appendFileSync(file,`${line(write.lines[0]!).slice(40)}\n`);
 else if(existsSync(file))appendFileSync(file,text+torn);
 else writeFileSync(file,text+torn);
 const time=(vectors.nowMs+step*1000-(write.ageMs??0))/1000;
 utimesSync(file,time,time);
};

test("the vectors are what the schema says",()=>{
 expect(new Ajv({strict:false}).validate({...schema.definitions.Vectors,definitions:schema.definitions},vectors)).toBe(true);
});

test("every step of the vectors reads what it says",async()=>{
 const store=temp(),origins=join(store,"v1","origins"),index=journalIndexV1(store,{horizonMs:vectors.horizonMs,now:()=>vectors.nowMs}),valid=new Ajv({strict:false}).compile({...schema.definitions.JournalPut});
 for(const [step,{name,write,refresh,history}] of vectors.steps.entries()){
  for(const entry of write)apply(origins,entry as unknown as Write,step);
  expect([name,await index.refresh()]).toEqual([name,refresh]);
  for(const [path,rows] of Object.entries(history as unknown as Record<string,[number,string,string,string|null,string|null][]>)){
   const expected=rows.map(([offset,origin,operation,sha,base])=>({hlc:hlc(offset,origin),origin,operation:operation as "link"|"put"|"delete",sha256:hex(sha),base:hex(base)}));
   expect([name,path,index.history(path)]).toEqual([name,path,expected]);
   expect(index.head(path)).toEqual(expected.at(-1));
   expect(index.history(path).every(put=>valid(put))).toBe(true);
  }
 }
 expect([...index.paths(vectors.nowMs-20000)].sort()).toEqual(["g","h"]);
});

test("a missing store and an unreadable origin are incomplete, an origin without segments is not",async()=>{
 const store=temp(),index=journalIndexV1(store,{horizonMs:1000});
 expect(await index.refresh()).toEqual({events:0,complete:false});
 mkdirSync(join(store,"v1","origins","quiet"),{recursive:true});
 expect(await index.refresh()).toEqual({events:0,complete:true});
 writeFileSync(join(store,"v1","origins","quiet","segments"),"not a folder");
 expect(await index.refresh()).toEqual({events:0,complete:false});
});

test("a cancelled refresh reads nothing and the next one reads all",async()=>{
 const store=temp(),index=journalIndexV1(store,{horizonMs:vectors.horizonMs,now:()=>vectors.nowMs});
 apply(join(store,"v1","origins"),vectors.steps[0]!.write[1] as unknown as Write,0);
 await expect(index.refresh(AbortSignal.abort())).rejects.toThrow();
 expect(await index.refresh()).toEqual({events:1,complete:true});
});

test("the python oracle reads the same",()=>{
 const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdout:"pipe",stderr:"pipe"});
 expect([run.stderr.toString(),run.exitCode]).toEqual(["",0]);
});
