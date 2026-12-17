import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {bootstrapSeedArgumentsV1,registryAuthorityDigestV1} from "../../🟨️.mjs";
import {launcherHandoffRefusedV1} from "../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🔐️authority/🧪️tests/🔣️.json" with {type:"json"};

const authority=join(import.meta.dir,"..","🔐️authority"),seed=join(import.meta.dir,"..","..","🦀️.rs"),registryPath=schema.const.registry;
const sha=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const real=readFileSync(join(import.meta.dir,"../../../../../../../..",registryPath),"utf8");

test("the authority vectors are exactly what the independent Python oracle computes",()=>{
 const run=spawnSync("python3",["-I",join(authority,"🧪️tests","🐍️oracle.py"),"--check"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});

test("the JavaScript installer and the Rust seed project a registry to the same authority",()=>{
 let judged=0;
 for(const row of vectors){
  if(row.canonical===null)continue;
  expect(registryAuthorityDigestV1(JSON.parse(row.registry)),row.name).toBe(sha(row.canonical));
  judged++;
 }
 expect(judged).toBeGreaterThan(10);
 for(const name of ["fraction in authority","negative zero in authority","implementation missing","entries missing","runtimes missing"]){
  const row=vectors.find(candidate=>candidate.name===name)!;
  expect(()=>registryAuthorityDigestV1(JSON.parse(row.registry)),name).toThrow();
 }
 const scratch=mkdtempSync(join(realpathSync(tmpdir()),"authority-")),program=join(scratch,"vectors");
 try{
  const rustc=spawnSync("rustc",["--edition=2024","--crate-name","authority_vectors","--test",join(authority,"🦀️.rs"),"-o",program],{encoding:"utf8"});
  expect(rustc.status,rustc.stderr).toBe(0);
  const run=spawnSync(program,[],{encoding:"utf8"});
  expect(run.status,run.stdout+run.stderr).toBe(0);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("editing texts never breaks a built seed, editing the runtime pin or the entries does",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"seed-authority-"))),root=join(base,"checkout"),binary=join(base,"seed"),entry=join(root,"entry.ts");
 try{
  const file=join(root,registryPath);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(join(root,"📋️project.json"),"{}");
  writeFileSync(join(root,"package.json"),"{}");
  writeFileSync(entry,"console.log(JSON.stringify(process.argv.slice(2)))");
  writeFileSync(file,real);
  const environment={...process.env,SEMIO_SEED_ROOT:root,SEMIO_SEED_RUNTIME:process.execPath,SEMIO_SEED_LAUNCHER_VERSION:"9.9.9",SEMIO_SEED_BUILD:entry,SEMIO_SEED_WORKSPACE:entry,SEMIO_SEED_REGISTRY:registryPath,SEMIO_SEED_AUTHORITY_SHA256:registryAuthorityDigestV1(JSON.parse(real))};
  const build=spawnSync("rustc",bootstrapSeedArgumentsV1(seed,binary),{env:environment,encoding:"utf8"});
  expect(build.status,build.stderr).toBe(0);
  const marker=(proof:string)=>`--semio-repo-registry-handoff={"root":${JSON.stringify(root)},"sha256":"${proof}"}`;
  const start=(proof:string)=>spawnSync(binary,[marker(proof),"run","x"],{cwd:root,env:{...process.env,SEMIO_WORKSPACE_ROOT:root},encoding:"utf8"});
  const edit=(change:(registry:any)=>void,indent?:number)=>{const value=JSON.parse(real);change(value);return JSON.stringify(value,null,indent)+"\n";};
  const accepted=(text:string)=>{writeFileSync(file,text);const run=start(sha(text));expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual(["repo","run","x"]);};
  const refused=(text:string|undefined,proof:string)=>{
   if(text===undefined)rmSync(file);else writeFileSync(file,text);
   const run=start(proof);
   expect(run.status,run.stderr).toBe(2);
   expect(run.stderr).toContain("Repository runtime registry handoff refused");
   expect(run.stderr).toContain("Übergabe der Repo-Laufzeitregistratur verweigert");
  };
  accepted(real);
  const verify=()=>spawnSync(binary,[marker(sha(readFileSync(file))),"--semio-seed-verify"],{cwd:root,env:{...process.env,SEMIO_WORKSPACE_ROOT:root},encoding:"utf8"});
  const verified=verify();
  expect(verified.status,verified.stderr).toBe(0);
  expect(verified.stdout).toBe("");
  expect(launcherHandoffRefusedV1(binary,root)).toBe(false);
  expect(launcherHandoffRefusedV1(join(base,"absent"),root)).toBe(false);
  accepted(edit(registry=>{registry.messages.ready.en+=" (edited)";},2));
  accepted(edit(registry=>{registry.languages=[...registry.languages].reverse();}));
  accepted("\n"+real);
  const bun=Object.keys(JSON.parse(real).runtimes)[0];
  const pinned=edit(registry=>{registry.runtimes[bun].version="0.0.1";});
  refused(pinned,sha(pinned));
  expect(verify().status).toBe(2);
  expect(verify().stderr).toContain("Repository runtime registry handoff refused");
  expect(launcherHandoffRefusedV1(binary,root)).toBe(true);
  const moved=edit(registry=>{registry.implementation.entries.build.script="elsewhere.ts";});
  refused(moved,sha(moved));
  const contract=edit(registry=>{registry.contract+=1;});
  refused(contract,sha(contract));
  refused(real+" x",sha(real+" x"));
  refused("{",sha("{"));
  refused(real,sha("another registry"));
  refused(real,"A".repeat(64));
  refused(real,"abc");
  refused(undefined,sha(real));
  if(process.platform!=="win32"){
   const target=join(base,"registry.json");
   writeFileSync(target,real);
   rmSync(file,{force:true});
   symlinkSync(target,file);
   const run=start(sha(real));
   expect(run.status).toBe(2);
   rmSync(file);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});
