import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,symlinkSync,writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname,join,relative,resolve } from "node:path";
import { projectRepoUiRustInputsV1,publishRepoUiRustInputsV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const workspace=resolve(import.meta.dirname,"../../../../../../../../..");

test("native CLI only requests the two UI Rust sources consumed by Cargo",()=>{
 const paths=projectRepoUiRustInputsV1(workspace).map(({path})=>path);
 expect(paths).toEqual(fixture.sources);
 const owner=join(workspace,"🧰️framework/🔨️modules/🖱️ui");
 expect(readFileSync(join(owner,"🌐️locale/🦀️.rs"),"utf8")).toContain("../"+relative(owner,join(workspace,paths[0]!)).replaceAll("\\","/"));
 expect(readFileSync(join(owner,"🎨️styling/🦀️.rs"),"utf8")).toContain(relative(join(owner,"🎨️styling"),join(workspace,paths[1]!)).replaceAll("\\","/"));
});

test("cold CLI input publication confines output and preserves current files",()=>{
 const plans=projectRepoUiRustInputsV1(workspace),database=new Database(":memory:");
 const count=database.query("SELECT CAST(?1 NOT IN ('cancelled', 'foreign-file', 'foreign-directory') AS INT) permit, CASE ?1 WHEN 'absent' THEN 2 WHEN 'stale' THEN 1 ELSE 0 END writes");
 try{for(const row of fixture.operations){
  const scratch=mkdtempSync(join(tmpdir(),"rho-")),root=join(scratch,"s"),foreign=join(scratch,"f"),files=plans.map(plan=>join(root,plan.path));
  const expected=count.get(row.kind) as {permit:number;writes:number};
  try{
   mkdirSync(root);mkdirSync(foreign);writeFileSync(join(foreign,"sentinel"),"unchanged");
   if(row.kind==="current"||row.kind==="stale")for(const [index,file] of files.entries()){
    mkdirSync(dirname(file),{recursive:true});writeFileSync(file,index===0&&row.kind==="stale"?"old compiler input":plans[index]!.content);
   }
   if(row.kind==="foreign-directory"){mkdirSync(dirname(dirname(files[0]!)),{recursive:true});symlinkSync(foreign,dirname(files[0]!),"junction");}
   if(row.kind==="foreign-file"){mkdirSync(dirname(files[0]!),{recursive:true});symlinkSync(join(foreign,"sentinel"),files[0]!,"file");}
   const check=()=>{if(row.kind==="cancelled")throw Error("cancelled");};
   const untouched=row.kind==="current"?files.map(file=>statSync(file,{bigint:true}).mtimeNs):undefined;
   expect(Boolean(expected.permit),row.kind).toBe(row.permitsPublication);
   expect(expected.writes,row.kind).toBe(row.writes);
   if(row.permitsPublication){
    expect(publishRepoUiRustInputsV1(root,plans,check),row.kind).toBe(row.writes);
    expect(files.map(file=>readFileSync(file,"utf8"))).toEqual(plans.map(plan=>plan.content));
    if(untouched)expect(files.map(file=>statSync(file,{bigint:true}).mtimeNs)).toEqual(untouched);
   }else expect(()=>publishRepoUiRustInputsV1(root,plans,check),row.kind).toThrow();
   expect(readFileSync(join(foreign,"sentinel"),"utf8")).toBe("unchanged");
  }finally{rmSync(scratch,{recursive:true,force:true});}
 }}finally{database.close();}
});
