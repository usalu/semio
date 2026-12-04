import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "../../../../🏗️build/🦀️rust-change/🧪️tests/🧭️ownership/🔣️.json" with {type:"json"};
import {rustReadCratesV1} from "../../../../🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts";
import {getWorkspaceRoot} from "../../../../🗂️workspaces/🟦️.ts";
import {cargoOwnedRequestV1,cargoSelectedPackagesV1} from "../🟦️.ts";

const ownership=join(import.meta.dir,"../../../../🏗️build/🦀️rust-change/🧪️tests/🧭️ownership");
const scratch=(run:(root:string)=>void|Promise<void>)=>async()=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-cargo-owner-"));try{for(const [path,text] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}await run(root);}finally{rmSync(root,{recursive:true,force:true});}};
const oracle=(()=>{const run=spawnSync("python3",["-I",join(ownership,"🐍️.py"),join(ownership,"🔣️.json")],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as {crates:Record<string,{workspace:string}>};})();

test("a package selector of every crate of the fixture resolves to the workspace manifest the independent Python oracle names, in every selector spelling, before the other arguments",scratch(root=>{
 for(const [name,row] of Object.entries(oracle.crates)){
  const manifest=join(root,row.workspace);
  for(const selector of [["-p",name],["--package",name],["--package="+name],["-p"+name],["-p",name+"@0.1.0"]])
   expect(cargoOwnedRequestV1(root,["check","--lib",...selector,"--","-p","other"]),name+" "+selector.join(" ")).toEqual(["check","--manifest-path",manifest,"--lib",...selector,"--","-p","other"]);
 }
}));

test("a request that names a manifest, selects no package, a glob, a registry package or only words after `--` stays as it is; packages of two workspaces are refused in both languages",scratch(root=>{
 for(const cargo of [["check","-p","lib","--manifest-path","x/Cargo.toml"],["check","--manifest-path=x/Cargo.toml","-p","lib"],["check","--workspace"],["test","--","-p","lib"],["check","-p","li*"],["check","-p","serde"],["check","-p"]])expect(cargoOwnedRequestV1(root,cargo),cargo.join(" ")).toEqual(cargo);
 expect(cargoSelectedPackagesV1(["check","-p","a","--package=b","-pc","--","-p","d"])).toEqual(["a","b","c"]);
 expect(()=>cargoOwnedRequestV1(root,["check","-p","lib","-p","p-a"])).toThrow(/different workspaces.*verschiedenen Workspaces/su);
 expect(cargoOwnedRequestV1(root,["check","-p","lib","-p","serde"])).toEqual(["check","--manifest-path",join(root,oracle.crates.lib!.workspace),"-p","lib","-p","serde"]);
}));

test("explicit manifests skip discovery while a selected package discovers the oracle workspace",scratch(root=>{
 let calls=0;
 const discover=(path:string)=>{calls++;return rustReadCratesV1(path);};
 for(const cargo of [["metadata","--no-deps","--manifest-path","🌎️hub/Cargo.toml"],["check","-p","lib","--manifest-path=🌎️hub/Cargo.toml"],["check","--workspace"]])expect(cargoOwnedRequestV1(root,cargo,undefined,discover)).toEqual(cargo);
 expect(calls).toBe(0);
 expect(cargoOwnedRequestV1(root,["check","-p","lib"],undefined,discover)).toEqual(["check","--manifest-path",join(root,oracle.crates.lib!.workspace),"-p","lib"]);
 expect(calls).toBe(1);
}));

test("a name defined in two workspaces is refused with both workspaces named",scratch(root=>{
 writeFileSync(join(root,"🌎️hub/api/Cargo.toml"),fixture.files["🌎️hub/api/Cargo.toml"].replace('name="hubapi"','name="lib"'));
 expect(()=>cargoOwnedRequestV1(root,["check","-p","lib"])).toThrow(/2 workspaces.*🌎️hub\/Cargo\.toml.*2 Workspaces/su);
}));

test("every crate of the Rust ownership graph of this checkout resolves to the manifest of its workspace (resolution only, nothing compiled; the 56+ crates of nested workspaces such as the xlsx standards and the mutation bridges included)",()=>{
 const root=getWorkspaceRoot(),crates=rustReadCratesV1(root),spaces=new Map<string,Set<string>>();
 for(const row of crates.values())spaces.set(row.name,new Set([...spaces.get(row.name)??[],row.workspace]));
 expect(crates.size).toBeGreaterThan(1000);
 for(const row of crates.values()){
  const cargo=["check","-p",row.name];
  if((spaces.get(row.name)?.size??0)>1){expect(()=>cargoOwnedRequestV1(root,cargo,crates),row.name).toThrow();continue;}
  const request=cargoOwnedRequestV1(root,cargo,crates);
  expect(request,row.name).toEqual(["check","--manifest-path",join(root,row.workspace),"-p",row.name]);
  expect(existsSync(request[2]!),row.name).toBe(true);
 }
 expect(cargoOwnedRequestV1(root,["check","-p","semio-s-artifact-stdio-xlsx-base"],crates)[2]).toBe(join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml"));
},600000);
