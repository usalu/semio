/** 🧨️ Contract: reading a stage refuses a new or changed path with U+FFFD in English and German and names it escaped; its deletion stays allowed, so damaged files can be removed.
 * @see ../../🟦️.ts landChangesetV1 */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landChangesetV1,landHashV1} from "../../🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const write=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};

test("every stage case is judged as declared",()=>{
 for(const row of fixture.cases){
  const directory=mkdtempSync(join(tmpdir(),"semio-land-damaged-"));
  try{
   const bases=Object.fromEntries(Object.entries(row.bases as unknown as Record<string,string|null>).map(([path,text])=>[path,text===null?null:landHashV1(new TextEncoder().encode(text))]));
   write(join(directory,"stage.json"),JSON.stringify({version:1,id:"damaged",lane:"agent",title:"",bases,deletes:row.deletes}));
   for(const [path,text] of Object.entries(row.tree as unknown as Record<string,string>))write(join(directory,"tree",path),text);
   if(row.refused===null){expect(landChangesetV1(directory).entries.map(entry=>[entry.op,entry.path]).sort(),row.name).toEqual([...row.changes].sort());continue;}
   let refusal:{key?:string;values?:{path:string}}={};
   try{landChangesetV1(directory);}catch(error){refusal=error as typeof refusal;}
   expect(refusal.key,row.name).toBe("land.path.damaged");
   const shown=row.refused.replaceAll("\uFFFD","\\u{FFFD}");
   expect(refusal.values!.path,row.name).toBe(shown);
   for(const language of ["en","de"] as const){const text=landTextV1(language,"path.damaged",refusal.values!);expect(text).toContain(shown);expect(text).toContain("U+FFFD");expect(text).not.toContain("\uFFFD");}
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("the stage cases are the same under the independent Python oracle",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout.trim()+run.stderr).toBe("");expect(run.status).toBe(0);
});
