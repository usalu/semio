/** 🗂️ Law: a stage that touches Rust asks cargo for its workspace before anything compiles; a manifest the stage broke ends the landing, one the live tree already has broken leaves the Rust gate unverified and uncompiled, and no answer judges nothing.
 * @see ../../🔬️gates/🦀️workspace/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1} from "../../🔬️gates/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

type Case=(typeof fixture)["cases"][number];
test("the fixture follows its schema and the independent oracle agrees with it",()=>{
 expect(new Ajv({strict:false,allowUnionTypes:true}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const {landWorkspaceVerdictV1,landWorkspaceErrorV1}=await import("../../🔬️gates/🦀️workspace/🟦️.ts");
 expect(landWorkspaceVerdictV1(row.overlay,row.live,{overlay:["/overlay"],live:["/live"]})).toBe(row.verdict as "passed");
 expect(landWorkspaceErrorV1(row.overlay.output,["/overlay"]).manifest??"Cargo.toml").toBe(row.manifest);
 expect(landWorkspaceErrorV1(row.overlay.output,["/overlay"]).by??"-").toBe(row.by);
});

const landing=async(row:Case,language:"en"|"de"="en")=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-workspace-")),asked:string[]=[],compiled:string[]=[],notices:string[]=[];
 try{
  const files={"Cargo.toml":"[workspace]\nmembers=[\"a\"]\n","a/Cargo.toml":"[package]\nname=\"probe\"\nversion=\"0.0.0\"\nedition=\"2021\"\n","a/src/lib.rs":"pub fn a(){}\n"};
  for(const tree of ["live","overlay"])for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(scratch,tree,path)),{recursive:true});writeFileSync(join(scratch,tree,path),text);}
  const changeset:LandChangesetV1={stage:{version:1,id:"ws",lane:"T1",title:"ws",bases:{},deletes:[]},entries:[{path:"a/src/lib.rs",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["a/src/lib.rs",new TextEncoder().encode(files["a/src/lib.rs"])]])};
  const policy=readLandPolicyV1();
  const rows=await landRunGatesV1({root:join(scratch,"live"),overlay:join(scratch,"overlay"),cacheDirectory:join(scratch,"cache"),changeset,language,bench:false},{
   workspace:async({tree,root,overlay,command})=>{asked.push(tree+" "+command.join(" "));const answer=tree==="live"?row.live:row.overlay;return {status:answer.status,output:answer.output.split("/"+tree).join(tree==="live"?root:overlay)};},
   rust:async()=>{compiled.push("rust");return {passed:true,lines:[]};},typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),notice:line=>{notices.push(line);},now:()=>0},{...policy,gates:{...policy.gates,affected:false}});
  return {check:rows.find(found=>found.id==="rust-workspace")!,rust:rows.find(found=>found.id==="rust")!,asked,compiled,notices};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};
const named=(name:string)=>fixture.cases.find(row=>row.name===name)!;

test("a manifest the stage broke is named, ends the landing and compiles nothing",async()=>{
 const {check,rust,asked,compiled}=await landing(named("the stage removes a member manifest"));
 expect(check).toMatchObject({status:"failed",verdict:"caused",blame:["a/Cargo.toml"]});
 expect(check.detail[0]).toContain("a/Cargo.toml is missing or broken, named by Cargo.toml");
 expect(rust.detail).toEqual(["not run: rust-workspace failed first"]);
 expect(compiled).toEqual([]);
 expect(asked).toEqual(["overlay cargo metadata --no-deps --format-version 1","live cargo metadata --no-deps --format-version 1"]);
},60_000);

test("a manifest broken on the live tree too is named in both languages, unverified, and compiles nothing",async()=>{
 for(const [language,words] of [["en","on the live tree too"],["de","auf dem Live-Stand"]] as const){
  const {check,rust,compiled,notices}=await landing(named("the same member is missing on the live tree"),language);
  expect([check.status,check.verdict,rust.status,rust.verdict]).toEqual(["unverified","unverified","unverified","unverified"]);
  expect(rust.detail[0]).toContain("a/Cargo.toml");
  expect(notices.join("\n")).toContain(words);
  expect(compiled).toEqual([]);
 }
},60_000);

test("no answer judges nothing and the Rust gate still runs",async()=>{
 const {check,rust,compiled}=await landing(named("cargo gave no answer"));
 expect(check.status).toBe("skipped");
 expect(rust.status).toBe("passed");
 expect(compiled).toEqual(["rust"]);
},60_000);

test("a dependency that never arrived on live is named with the package that wants it, in the check and the Rust gate",async()=>{
 const {check,rust,compiled}=await landing(named("a path dependency that never arrived names the package that wants it"));
 expect([check.status,rust.status,compiled]).toEqual(["unverified","unverified",[]]);
 expect(rust.detail[0]).toContain("b/Cargo.toml, named by a,");
},60_000);
