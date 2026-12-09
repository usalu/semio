import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import texts from "../../../🚉️land/📖️texts/🔣️.json" with {type:"json"};
import {landTextV1,landUnverifiedKeyV1} from "../../../🚉️land/📖️texts/🟦️.ts";
import {landTouchedCratesV1} from "../../../🚉️land/🔬️gates/🟦️.ts";
import {readRustPolicyV1,rustGraphV1,rustSelectionsV1,rustTouchedCratesV1} from "../../🟦️.ts";
import {rustLockPackagesV1,rustLockSelectionV1,rustWorkspaceSelectionV1} from "../../🔒️lock/🟦️.ts";
import {rustGateV1,rustScopeOfV1} from "../../🚦️gate/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-lock-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
const oracle=JSON.parse(python.stdout) as {lock:Record<string,string[]>;manifest:Record<string,string[]|null>};
const toolchain=["nightly","stable","1.94.0"].map(name=>spawnSync("rustup",["which","cargo","--toolchain",name],{encoding:"utf8"})).find(row=>row.status===0)?.stdout.trim();
const cargo=toolchain===undefined?undefined:[toolchain],tools=toolchain===undefined?process.env:{...process.env,PATH:dirname(toolchain)+delimiter+(process.env.PATH??""),RUSTC:join(dirname(toolchain),"rustc"),RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:""};
const crate=(name:string,deps:string)=>"[package]\nname=\""+name+"\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[dependencies]\n"+deps;
const members=["a","b","c","d"];
const checkout=(directory:string,name:string,ext:string,lock:string):string=>{
 const root=join(directory,name);
 write(root,"Cargo.toml","[workspace]\nmembers=[\"a\",\"b\",\"c\",\"d\"]\nresolver=\"2\"\n");
 write(root,"a/Cargo.toml",crate("a","ext={path=\"../../"+name+"-ext\"}\n"));write(root,"a/src/lib.rs","");
 write(root,"b/Cargo.toml",crate("b","a={path=\"../a\"}\n"));write(root,"b/src/lib.rs","");
 write(root,"c/Cargo.toml",crate("c","b={path=\"../b\"}\n"));write(root,"c/src/lib.rs","");
 write(root,"d/Cargo.toml",crate("d",""));write(root,"d/src/lib.rs","");
 write(directory,name+"-ext/Cargo.toml","[package]\nname=\"ext\"\nversion=\""+ext+"\"\nedition=\"2021\"\n[workspace]\n");write(directory,name+"-ext/src/lib.rs","");
 write(root,"Cargo.lock",lock);
 return root;
};
const entry=(path:string)=>({path,op:"write" as const});
const changeset=(paths:readonly string[])=>({stage:{version:1 as const,id:"lock",lane:"RG1",title:"t",bases:{},deletes:[]},entries:paths.map(entry),bytes:new Map<string,Uint8Array>()}) as never;
const lockText=(directory:string,name:string,ext:string):string=>{
 const root=checkout(directory,name,ext,"");
 const run=spawnSync(cargo![0]!,[...cargo!.slice(1),"generate-lockfile","--offline","--manifest-path",join(root,"Cargo.toml")],{encoding:"utf8",env:tools});
 expect(run.status,run.stderr).toBe(0);
 return readFileSync(join(root,"Cargo.lock"),"utf8");
};

test("the lock selection of every fixture pair equals the expected members and the independent Python recomputation",()=>{
 expect(python.status,python.stderr).toBe(0);
 for(const row of fixture.lock){
  const found=rustLockSelectionV1(row.base,row.staged,row.members);
  expect(found,row.id+": "+row.why).toEqual(row.expected);
  expect(oracle.lock[row.id],row.id+" oracle").toEqual(row.expected);
 }
});

test("the workspace manifest selection of every fixture pair equals the expected members or is undecidable, as the independent Python recomputation says",()=>{
 for(const row of fixture.manifest){
  const found=rustWorkspaceSelectionV1(row.base,row.staged,new Map(Object.entries(row.inherits).map(([name,keys])=>[name,new Set(keys)])));
  expect(found===undefined?null:found,row.id+": "+row.why).toEqual(row.expected);
  expect(oracle.manifest[row.id],row.id+" oracle").toEqual(row.expected);
 }
});

test("the lock reader resolves every dependency edge form to the package it names and keeps both versions of a duplicated package apart",()=>{
 const rows=rustLockPackagesV1(fixture.lock.find(row=>row.id==="disambiguated-edge")!.staged!),byId=new Map(rows.map(row=>[row.id,row])),registry="registry+https://github.com/rust-lang/crates.io-index";
 expect(rows.length).toBe(8);
 expect(byId.get("d 0.1.0")!.needs).toEqual(["rand 0.8.0 ("+registry+")","tracing 0.2.0 ("+registry+")"]);
 expect(byId.get("a 0.1.0")!.needs).toEqual(["tracing 0.1.0 ("+registry+")"]);
 expect(byId.get("b 0.1.0")!.needs).toEqual(["a 0.1.0"]);
});

test.skipIf(cargo===undefined)("the selection equals the direct dependents the third-party `cargo tree --invert --depth 1` lists for a real lock change, and the scope closure reaches the rest",scratch(directory=>{
 const run=(root:string,ext:string)=>spawnSync(cargo![0]!,[...cargo!.slice(1),"tree","--offline","--workspace","--invert","ext@"+ext,"--depth","1","--prefix","none","--manifest-path",join(root,"Cargo.toml")],{encoding:"utf8",env:tools});
 const base=lockText(directory,"base","0.1.0"),staged=lockText(directory,"staged","0.1.1");
 const listed=run(join(directory,"staged"),"0.1.1");
 expect(listed.status,listed.stderr).toBe(0);
 const dependents=[...new Set(listed.stdout.split("\n").map(line=>line.trim().split(" ")[0]!).filter(name=>members.includes(name)))].sort();
 expect(dependents).toEqual(["a"]);
 expect(rustLockSelectionV1(base,staged,members)).toEqual(dependents);
 expect(rustLockSelectionV1(base,base,members)).toEqual([]);
}));

test("a Cargo.lock edit selects the crates whose resolved dependencies changed, not every member of its workspace, in the touched crates, the land gate and the scope",scratch(directory=>{
 const pick=(id:string)=>fixture.lock.find(item=>item.id===id)!,pair=(id:string)=>({live:checkout(directory,"live-"+id,"0.1.0",pick(id).base!),overlay:checkout(directory,"overlay-"+id,"0.1.0",pick(id).staged!)});
 for(const [id,expected] of [["identical",[]],["transitive-bump",["d"]],["leaf-bump",["a"]],["edge-removed",["c"]]] as const){
  const {live,overlay}=pair(id),graph=rustGraphV1(overlay);
  expect(rustTouchedCratesV1(graph,["Cargo.lock"])).toEqual(members);
  expect(rustTouchedCratesV1(graph,["Cargo.lock"],undefined,rustSelectionsV1(graph,["Cargo.lock"],{before:live,after:overlay}))).toEqual(expected);
  expect(landTouchedCratesV1(overlay,changeset(["Cargo.lock"]),undefined,live),id).toEqual(expected);
 }
 for(const [id,touched,dependents] of [["edge-removed",["c"],[]],["leaf-bump",["a"],["b","c"]]] as const){
  const {live,overlay}=pair(id),scope=rustScopeOfV1({root:live,overlay,entries:[entry("Cargo.lock")],bytes:new Map([["Cargo.lock",new TextEncoder().encode(pick(id).staged!)]])});
  expect(scope.scope.touched).toEqual([...touched]);
  expect(scope.scope.dependents.map(row=>row.crate)).toEqual([...dependents]);
 }
}));

test("a workspace manifest edit confined to workspace.dependencies selects the inheriting members, any other edit every member",scratch(directory=>{
 const manifest=(extra:string)=>"[workspace]\nmembers=[\"a\",\"b\",\"c\",\"d\"]\nresolver=\"2\"\n[workspace.dependencies]\nserde=\"1.0.0\"\n"+extra;
 const live=checkout(directory,"live","0.1.0",""),overlay=checkout(directory,"overlay","0.1.0","");
 write(live,"Cargo.toml",manifest(""));
 write(live,"a/Cargo.toml",crate("a","serde={workspace=true}\n"));write(overlay,"a/Cargo.toml",crate("a","serde={workspace=true}\n"));
 write(overlay,"Cargo.toml",manifest("").replace("serde=\"1.0.0\"","serde=\"1.0.1\""));
 expect(landTouchedCratesV1(overlay,changeset(["Cargo.toml"]),undefined,live)).toEqual(["a"]);
 write(overlay,"Cargo.toml",manifest("[profile.release]\nlto=true\n"));
 expect(landTouchedCratesV1(overlay,changeset(["Cargo.toml"]),undefined,live)).toEqual(members);
}));

test("a scope past the crate cap is a typed too-large refusal with its own text in both languages, never a host budget expiry",scratch(async directory=>{
 const row=fixture.lock.find(item=>item.id==="leaf-bump")!,limits=readRustPolicyV1({...policy,gate:{...policy.gate,maximumCrates:2,groupCrates:1,fanout:{workers:1,rounds:1}}});
 const live=checkout(directory,"live","0.1.0",row.base!),overlay=checkout(directory,"overlay","0.1.0",row.staged!);
 const result=await rustGateV1({root:live,overlay,changeset:{stage:{version:1 as const,id:"lock",lane:"RG1",title:"t",bases:{},deletes:[]},entries:[entry("Cargo.lock")],bytes:new Map([["Cargo.lock",new TextEncoder().encode(row.staged!)]])} as never,language:"en"},{known:async()=>new Map(),fleet:async()=>{throw Error("no group may run");},local:async()=>{throw Error("no group may run");}},limits);
 expect(result.unverified).toBe(true);
 expect(result.reason).toBe("too-large");
 expect(result.verdict.touched).toEqual(["a"]);
 expect(result.verdict.dependents).toEqual(["b","c"]);
 expect(landUnverifiedKeyV1("rust","too-large")).toBe("gate.too-large");
 expect(landUnverifiedKeyV1("rust")).toBe("gate.unverified");
 expect(landTextV1("en","gate.too-large",{gate:"rust",seconds:1,running:"x"})).toContain("split");
 expect(landTextV1("de","gate.too-large",{gate:"rust",seconds:1,running:"x"})).toContain("aufteilen");
 expect(texts.messages["gate.too-large"].en).not.toContain("host budget");
}));
