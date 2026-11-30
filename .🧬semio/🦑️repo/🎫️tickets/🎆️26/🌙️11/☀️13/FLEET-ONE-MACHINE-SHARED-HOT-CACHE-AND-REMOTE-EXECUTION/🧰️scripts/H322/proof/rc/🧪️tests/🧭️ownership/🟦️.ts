import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {rustArgumentsV1,rustGraphV1,rustPlanV1,rustKindOfWorkspaceV1} from "../../🟦️.ts";
import {rustGroupOfManifestsV1,rustReadManifestV1} from "../../🧭️ownership/🟦️.ts";
import {rustScopeOfV1} from "../../🚦️gate/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-owner-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const checkout=(directory:string,name:string,edit:Readonly<Record<string,string>>={}):string=>{const root=join(directory,name);for(const [path,text] of Object.entries({...fixture.files,...edit}))write(root,path,text);return root;};
const python=()=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as {owners:Record<string,string|null>;crates:Record<string,{workspace:string;needs:string[];directory:string}>};};
const oracle=python();
const artifact="✏️s/🔌️plugins/p/🗿️artifacts/a/Cargo.toml";

test("the owner of a path, the workspace of a crate and its dependencies equal the independent Python oracle and the fixture (a source mounted outside the manifest directory belongs to its crate, renamed and path dependencies are found, a nested and an artifact workspace are not the root one)",scratch(directory=>{
 const graph=rustGraphV1(checkout(directory,"live"));
 expect(Object.keys(oracle.crates).sort()).toEqual([...graph.directories.keys()].sort());
 for(const [crate,row] of Object.entries(oracle.crates)){
  expect(graph.directories.get(crate),crate).toBe(row.directory);
  expect(graph.workspaces.get(crate),crate).toBe(row.workspace);
  expect([...graph.dependencies.get(crate)!],crate).toEqual(row.needs);
 }
 const owners=Object.fromEntries(Object.keys(fixture.owners).map(path=>{let at=path,found:string|null=null;for(at=dirname(at);at!=="."&&at!=="/";at=dirname(at)){const crate=graph.owners.get(at);if(crate!==undefined){found=crate;break;}}return [path,found];}));
 expect(owners).toEqual(oracle.owners);
 expect(owners).toEqual(fixture.owners);
 expect(graph.workspaces.get("hubapi")).toBe("🌎️hub/Cargo.toml");
 expect(graph.workspaces.get("p-a")).toBe(artifact);
 expect(graph.workspaces.get("lib")).toBe("Cargo.toml");
}));

test("cargo metadata (third party) names the same workspace root for every crate of the nested and the artifact workspace",scratch(directory=>{
 if(spawnSync("cargo",["--version"],{encoding:"utf8"}).status!==0)return;
 const root=checkout(directory,"live"),graph=rustGraphV1(root);
 for(const crate of ["hubapi","p-a","p-a-schema","lib"]){
  const run=spawnSync("cargo",["metadata","--no-deps","--offline","--format-version","1","--manifest-path",join(root,graph.directories.get(crate)!,"Cargo.toml")],{encoding:"utf8",env:{...process.env,CARGO_TARGET_DIR:join(directory,"target")}});
  expect(run.status,run.stderr).toBe(0);
  const metadata=JSON.parse(run.stdout) as {workspace_root:string};
  expect(realpathSync(metadata.workspace_root),crate).toBe(realpathSync(join(root,graph.workspaces.get(crate)!,"..")));
 }
}));

test("a staged change of a source mounted outside its manifest directory touches its crate and reaches the dependents that name the changed item, and the plan groups them per Cargo workspace with the manifest argument and the real target of an artifact",scratch(directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",fixture.edit),edit=fixture.edit as Record<string,string>;
 const seen=rustScopeOfV1({root:live,overlay,entries:Object.keys(edit).map(path=>({path,op:"write" as const})),bytes:new Map(Object.entries(edit).map(([path,text])=>[path,new TextEncoder().encode(text)] as const))});
 expect(seen.scope.touched).toEqual(["p-a-schema"]);
 expect(seen.scope.dependents.map(row=>row.crate)).toEqual(["p-a"]);
 const groups=rustPlanV1(seen.graph,seen.scope,undefined);
 expect(groups.map(group=>[group.crates,group.workspace])).toEqual([[["p-a-schema"],artifact],[["p-a"],artifact]]);
 expect(rustArgumentsV1({id:0,crates:["p-a","p-a-schema"],jobs:fixture.jobs,workspace:artifact},"check")).toEqual([...policy.gate.prefix,"check","--keep-going","--lib","--message-format=json","--manifest-path",artifact,"--jobs",String(fixture.jobs),"-p","p-a","-p","p-a-schema"]);
 expect(rustArgumentsV1({id:0,crates:["hubapi"],jobs:1,workspace:"🌎️hub/Cargo.toml"},"check")).toEqual([...policy.gate.prefix,"check","--keep-going","--tests","--message-format=json","--manifest-path","🌎️hub/Cargo.toml","--jobs","1","-p","hubapi"]);
 expect(rustArgumentsV1({id:0,crates:["lib"],jobs:1,workspace:"Cargo.toml"},"check")).not.toContain("--manifest-path");
 expect(rustKindOfWorkspaceV1(artifact).kind).toBe("artifact");
 expect(rustKindOfWorkspaceV1("🌎️hub/Cargo.toml").kind).toBe("native");
}));

test("the manifests of a gate give their crates and the one workspace they share; a manifest without a package or manifests of two workspaces are refused",scratch(directory=>{
 const root=checkout(directory,"live");
 const base="✏️s/🔌️plugins/p/🗿️artifacts/a";
 expect(rustGroupOfManifestsV1(root,[base+"/📦️packages/🦀️rust/Cargo.toml",base+"/🏅️s/📦️packages/🦀️rust/Cargo.toml"])).toEqual({crates:["p-a","p-a-schema"],workspace:artifact});
 expect(rustGroupOfManifestsV1(root,["🧰️framework/lib/Cargo.toml"])).toEqual({crates:["lib"],workspace:"Cargo.toml"});
 expect(()=>rustGroupOfManifestsV1(root,[base+"/Cargo.toml"])).toThrow("rust-manifest-without-package");
 expect(()=>rustGroupOfManifestsV1(root,["🌎️hub/api/Cargo.toml","🧰️framework/lib/Cargo.toml"])).toThrow("rust-manifests-in-2-workspaces");
}));

test("a manifest is read as TOML: path, renamed, workspace-inherited and target-specific dependencies, mounted target paths, and an unreadable text is a manifest without a package",()=>{
 const row=rustReadManifestV1('[package]\nname="x"\nworkspace="../.."\nbuild="gen/build.rs"\n[lib]\npath="../../🦀️.rs"\n[[bin]]\nname="b"\npath="bin/main.rs"\n[dependencies]\na={path="../a"}\nb={package="real",version="1"}\nc.workspace=true\n[target.\'cfg(unix)\'.dependencies]\nd="1"\n[workspace.dependencies]\nc={package="shared-c",path="../c"}\n');
 expect(row.name).toBe("x");
 expect(row.workspace).toBe("../..");
 expect(row.targets).toEqual(["../../🦀️.rs","bin/main.rs","gen/build.rs"]);
 expect(row.dependencies.map(dependency=>[dependency.key,dependency.package??null,dependency.path??null,dependency.inherited])).toEqual([["a",null,"../a",false],["b","real",null,false],["c",null,null,true],["d",null,null,false]]);
 expect(row.workspaceDependencies.get("c")).toBe("shared-c");
 expect(rustReadManifestV1("[package\nname=").name).toBeUndefined();
});

// proof build 1795987649.0974238: a result is never reused for another build of the siblings this file reads
