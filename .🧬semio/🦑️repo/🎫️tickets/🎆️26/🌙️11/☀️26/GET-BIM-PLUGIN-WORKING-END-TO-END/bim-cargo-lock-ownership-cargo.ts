import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";
import { cargoLockOwnerInputsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import fixture from "./bim-cargo-lock-ownership.vectors.json";

const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","lock-cargo-"));
const controller=new AbortController(),{signal}=controller;
const cancel=()=>controller.abort(new Error("Cargo ownership proof cancelled"));
const deadline=setTimeout(cancel,50_000);
process.once("SIGINT",cancel);
process.once("SIGTERM",cancel);
try{
  const manifests=new Map(Object.entries(fixture.manifests));
  for(const name of fixture.leafPackages){
    manifests.set(name+"/Cargo.toml",`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n`);
  }
  for(const [name,text] of manifests){
    const path=join(root,name);
    await mkdir(dirname(path),{recursive:true});
    await writeFile(path,text,{flag:"wx"});
    if(!text.includes("[package]"))continue;
    const source=join(dirname(path),"src");
    await mkdir(source);
    await writeFile(join(source,"lib.rs"),"pub fn probe() {}\n",{flag:"wx"});
  }
  const workspace=join(root,fixture.workspace);
  const child=Bun.spawn(["repo","tools","exec","--cwd",workspace,"cargo","--","generate-lockfile","--offline",
    "--manifest-path",join(workspace,"Cargo.toml")],{cwd:process.cwd(),env:{...process.env,SEMIO_LANGUAGE:"en"},
    stdout:"inherit",stderr:"inherit",signal});
  const code=await child.exited;
  signal.throwIfAborted();
  assert.equal(code,0,"Cargo could not resolve the isolated ownership fixture");
  const lock=runtimeParseTomlV1(await readFile(join(workspace,"Cargo.lock"),"utf8")) as { package:{name:string;source?:string}[] };
  const names=new Set(lock.package.filter(row=>row.source===undefined).map(row=>row.name));
  const closure=new Set(cargoLockOwnerInputsV1(workspace,fixture.members.map(path=>join(root,path)))
    .map(path=>relative(root,path).split(sep).join("/")));
  assert.ok(["host-app","foreign-member","build-tool","used-foreign"].every(name=>names.has(name)),"Cargo omitted a real inherited dependency");
  for(const path of fixture.ignored){
    assert.ok(!closure.has(path)&&!names.has(dirname(path)),"An unused workspace catalog dependency reached the lock");
  }
  for(const [path,text] of manifests){
    const name=runtimeParseTomlV1(text) as {package?:{name:string}};
    if(name.package?.name&&names.has(name.package.name))assert.ok(closure.has(path),"The planner missed Cargo package "+name.package.name);
  }
  console.log(JSON.stringify({lockPackages:[...names].sort(),closure:[...closure].sort()}));
}finally{
  clearTimeout(deadline);
  process.off("SIGINT",cancel);
  process.off("SIGTERM",cancel);
  await rm(root,{recursive:true,force:true});
}
