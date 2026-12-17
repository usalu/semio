import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {retainedCompilerFileCountV1} from "../../📥️snapshot/🟦️.ts";
import sourceSchema from "../../../../../📤️publication/📥️sources/🧬️schema/🔣️.json";
import {renderRepoErrorV1,type RepoErrorV1} from "../../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import fixture from "./🔣️.json";

/** 🧮️ Contract: a retained compiler closure is bounded by its distinct file blobs, never by its directory and absent probe rows; the refusal names the observed count and the limit in English and German; equal to an independent Python count.
 * @see ../../📥️snapshot/🟦️.ts */
const digest=(index:number)=>index.toString(16).padStart(64,"0");
const rowsOf=(row:typeof fixture.cases[number])=>[
 ...Array.from({length:row.files},(_,index)=>({path:"/f/"+index,kind:"file" as const,custody:"current" as const,sha256:digest(index+1)})),
 ...Array.from({length:row.duplicates},(_,index)=>({path:"/d/"+index,kind:"file" as const,custody:"current" as const,sha256:digest(1)})),
 ...Array.from({length:row.directories},(_,index)=>({path:"/dir/"+index,kind:"directory" as const,custody:"current" as const,sha256:digest(index+1)})),
 ...Array.from({length:row.absents},(_,index)=>({path:"/a/"+index,kind:"absent" as const,custody:"current" as const,sha256:null}))];
test("the file bound counts distinct file blobs only and refuses bilingually with observed count and limit, equal to Python",()=>{
 const limit=sourceSchema.properties.maximumFiles.const,run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify({limit,cases:fixture.cases})],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout);
 fixture.cases.forEach((row,at)=>{
  const rows=rowsOf(row);let error:RepoErrorV1|undefined;let count=-1;
  try{count=retainedCompilerFileCountV1(rows);}catch(caught){error=caught as RepoErrorV1;}
  expect(error===undefined,row.name).toBe(row.accepted);
  expect(expected[at].accepted,row.name).toBe(row.accepted);
  if(row.accepted)expect(count,row.name).toBe(expected[at].observed);
  else{const en=renderRepoErrorV1(error!,"en"),de=renderRepoErrorV1(error!,"de");expect(en,row.name).toContain(String(expected[at].observed)+" distinct files");expect(en,row.name).toContain("limit of "+(limit-2));expect(de,row.name).toContain(String(expected[at].observed)+" verschiedene Dateien");expect(de,row.name).toContain("Grenze von "+(limit-2));}
 });
});
