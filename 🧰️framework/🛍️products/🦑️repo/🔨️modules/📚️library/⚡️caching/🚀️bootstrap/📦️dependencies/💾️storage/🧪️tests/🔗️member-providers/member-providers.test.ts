import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {discardJavascriptDependencyGenerationV1,javascriptDependencyMissingMemberProvidersOfDirectoryV1,javascriptDependencyMissingMemberProvidersV1,javascriptDependencyProviderMissingRefusalV1,javascriptDependencyProviderStateV1,refuseJavascriptDependencyProviderMissingV1} from "../../🟦️.ts";
import {readyProviderFaultV1} from "../../../../../../🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
import {renderRepoErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {sealJavascriptDependencyGenerationV1,unsealJavascriptDependencyGenerationV1} from "../../🔒️seal/🟦️.ts";
import fixture from "./🔣️.json";

test("provider diagnostic distinguishes absent entries, directories and live or dangling links",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"provider-state-"))),modules=join(root,"node_modules","@scope");
 try{
  mkdirSync(modules,{recursive:true});
  expect(javascriptDependencyProviderStateV1(root,"@scope/absent")).toBe("absent");
  mkdirSync(join(modules,"directory"));
  expect(javascriptDependencyProviderStateV1(root,"@scope/directory")).toBe("directory");
  writeFileSync(join(modules,"file"),"x");
  expect(javascriptDependencyProviderStateV1(root,"@scope/file")).toBe("file");
  symlinkSync("directory",join(modules,"live"),"dir");symlinkSync("missing-target",join(modules,"dangling"),"dir");
  expect(javascriptDependencyProviderStateV1(root,"@scope/live")).toBe("link");
  expect(javascriptDependencyProviderStateV1(root,"@scope/dangling")).toBe("dangling link to missing-target");
 }finally{rmSync(root,{recursive:true,force:true});}
});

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
   for(const file of files){mkdirSync(dirname(file.path),{recursive:true});writeFileSync(file.path,file.bytes);}
   const found=javascriptDependencyMissingMemberProvidersV1(box,files);
   db.run("drop table if exists planned");db.run("drop table if exists present");db.run("create table planned(name text)");db.run("create table present(name text)");
   for(const name of row.members)if(name!==null)db.run("insert into planned values (?)",[name]);
   for(const [name,kind] of Object.entries(row.links))if(kind!=="dangling")db.run("insert into present values (?)",[name]);
   const oracle=db.query<{name:string},[]>("select name from planned except select name from present order by name").all().map(entry=>entry.name);
   expect([...found],row.name).toEqual(row.missing);
   expect([...javascriptDependencyMissingMemberProvidersOfDirectoryV1(box)],row.name).toEqual(row.missing);
   expect(oracle,row.name).toEqual(row.missing);
  }finally{rmSync(box,{recursive:true,force:true});}
 }
});

test("the missing-provider refusal is declared, bilingual and still names its parts to the readiness loop",()=>{
 const {package:name,range,from,manifest}=fixture.refusal,refusal=refuseJavascriptDependencyProviderMissingV1(name,range,from,manifest,"dangling link to missing-target");
 const en=renderRepoErrorV1(refusal,"en"),de=renderRepoErrorV1(refusal,"de");
 expect(en).toContain("Required declared runtime provider missing");expect(de).toContain("Erforderlicher deklarierter Laufzeit-Provider fehlt");expect(en).toContain("state: dangling link to missing-target");expect(de).toContain("Zustand: dangling link to missing-target");
 for(const text of [en,de])expect(readyProviderFaultV1("tools",[text])).toEqual({package:name,range,manifest});
});

test("only the declared missing-provider refusal marks a completed generation as defective, so the producer builds it again",()=>{
 const {package:name,range,from,manifest}=fixture.refusal;
 expect(javascriptDependencyProviderMissingRefusalV1(refuseJavascriptDependencyProviderMissingV1(name,range,from,manifest))).toBe(true);
 for(const other of [Error("Required declared runtime provider missing"),Error("Declared execution work capacity exceeded"),"text",null,undefined])expect(javascriptDependencyProviderMissingRefusalV1(other)).toBe(false);
});

/** 🪤️ A sealed generation that its receipt calls ready but whose tree lacks a member provider link is removed whole, a complete one stays: judged against the same SQL set difference. */
test("a ready generation lacking a member provider link is discarded whole and a complete one is kept",async()=>{
 const db=new Database(":memory:");
 for(const row of fixture.cases){
  const root=realpathSync(mkdtempSync(join(tmpdir(),"member-providers-store-"))),directory=join(root,"j","07c216e0176dc54f1c7e");
  try{
   const files=row.members.map((name,index)=>({path:join(directory,"w",String(index),"package.json"),bytes:Buffer.from(JSON.stringify(name===null?{}:{name}))}));
   for(const file of files){mkdirSync(dirname(file.path),{recursive:true});writeFileSync(file.path,file.bytes);}
   writeFileSync(join(directory,"bindings.json"),"{}");
   for(const [name,kind] of Object.entries(row.links)){
    const path=join(directory,"node_modules",...name.split("/"));mkdirSync(dirname(path),{recursive:true});
    if(kind==="directory")mkdirSync(path);else symlinkSync(kind==="link"?directory:join(directory,"absent-target"),path);
   }
   sealJavascriptDependencyGenerationV1(directory);
   db.run("drop table if exists planned");db.run("drop table if exists present");db.run("create table planned(name text)");db.run("create table present(name text)");
   for(const name of row.members)if(name!==null)db.run("insert into planned values (?)",[name]);
   for(const [name,kind] of Object.entries(row.links))if(kind!=="dangling")db.run("insert into present values (?)",[name]);
   const defective=db.query<{name:string},[]>("select name from planned except select name from present").all().length>0;
   if(javascriptDependencyMissingMemberProvidersV1(directory,files).length>0)await discardJavascriptDependencyGenerationV1(root,directory,async()=>{});
   expect(existsSync(directory),row.name).toBe(!defective);
   expect(defective,row.name).toBe(row.missing.length>0);
  }finally{if(existsSync(directory))unsealJavascriptDependencyGenerationV1(directory);rmSync(root,{recursive:true,force:true});}
 }
});

test("only an exact generation directory of the store container is discarded",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"member-providers-store-")));
 try{
  mkdirSync(join(root,"j","07c216e0176dc54f1c7e"),{recursive:true});mkdirSync(join(root,"other"),{recursive:true});mkdirSync(join(root,"j","short"),{recursive:true});symlinkSync(join(root,"other"),join(root,"j","aaaaaaaaaaaaaaaaaaaa"));
  for(const bad of [join(root,"other"),join(root,"j","short"),join(root,"j","aaaaaaaaaaaaaaaaaaaa"),join(root,"j","07c216e0176dc54f1c7e","w")]){
   mkdirSync(join(root,"j","07c216e0176dc54f1c7e","w"),{recursive:true});
   await expect(discardJavascriptDependencyGenerationV1(root,bad,async()=>{})).rejects.toThrow();
  }
  expect(existsSync(join(root,"other"))).toBe(true);expect(existsSync(join(root,"j","07c216e0176dc54f1c7e","w"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
