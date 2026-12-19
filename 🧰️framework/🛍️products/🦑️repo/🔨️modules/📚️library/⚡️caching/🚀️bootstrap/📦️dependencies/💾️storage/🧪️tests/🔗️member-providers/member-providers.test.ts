import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {javascriptDependencyMissingMemberProvidersV1,refuseJavascriptDependencyProviderMissingV1} from "../../🟦️.ts";
import {readyProviderFaultV1} from "../../../../../../🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
import {renderRepoErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import fixture from "./🔣️.json";

/** 🔗️ A generation whose member has no provider link is incomplete (the cross-tree `@semio-tech/print` of g1-m13), judged against a SQL set difference of planned and present names. */
test("members without a usable provider link are found, as a SQL set difference finds them",()=>{
 const db=new Database(":memory:");
 for(const row of fixture.cases){
  const box=realpathSync(mkdtempSync(join(tmpdir(),"member-providers-")));
  try{
   const files=row.members.map((name,index)=>({path:join(box,"w",String(index),"package.json"),bytes:Buffer.from(JSON.stringify(name===null?{}:{name}))}));
   for(const [name,kind] of Object.entries(row.links)){
    const path=join(box,"node_modules",...name.split("/"));mkdirSync(dirname(path),{recursive:true});
    if(kind==="directory")mkdirSync(path);else symlinkSync(kind==="link"?box:join(box,"absent-target"),path);
   }
   const found=javascriptDependencyMissingMemberProvidersV1(box,files);
   db.run("drop table if exists planned");db.run("drop table if exists present");db.run("create table planned(name text)");db.run("create table present(name text)");
   for(const name of row.members)if(name!==null)db.run("insert into planned values (?)",[name]);
   for(const [name,kind] of Object.entries(row.links))if(kind!=="dangling")db.run("insert into present values (?)",[name]);
   const oracle=db.query<{name:string},[]>("select name from planned except select name from present order by name").all().map(entry=>entry.name);
   expect([...found],row.name).toEqual(row.missing);
   expect(oracle,row.name).toEqual(row.missing);
  }finally{rmSync(box,{recursive:true,force:true});}
 }
});

test("the missing-provider refusal is declared, bilingual and still names its parts to the readiness loop",()=>{
 const {package:name,range,from,manifest}=fixture.refusal,refusal=refuseJavascriptDependencyProviderMissingV1(name,range,from,manifest);
 const en=renderRepoErrorV1(refusal,"en"),de=renderRepoErrorV1(refusal,"de");
 expect(en).toContain("Required declared runtime provider missing");expect(de).toContain("Erforderlicher deklarierter Laufzeit-Provider fehlt");
 for(const text of [en,de])expect(readyProviderFaultV1("tools",[text])).toEqual({package:name,range,manifest});
});
