import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {rustClassifyV1,rustGraphOfIndexV1,rustScopeV1} from "../../🟦️.ts";
import {rustManifestObservableV1} from "../../📜️manifest/🟦️.ts";

const tables=policy.dependencyTables;
const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
const oracle=JSON.parse(python.stdout) as Record<string,boolean>;
const toolchain=["nightly","stable","1.94.0"].map(name=>spawnSync("rustup",["which","cargo","--toolchain",name],{encoding:"utf8"})).find(row=>row.status===0)?.stdout.trim();
const tools=toolchain===undefined?process.env:{...process.env,PATH:dirname(toolchain)+delimiter+(process.env.PATH??""),RUSTC:join(dirname(toolchain),"rustc"),RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:""};
const write=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const encoder=new TextEncoder();

test("the observability of every fixture pair equals the expectation and the independent Python recomputation",()=>{
 expect(python.status,python.stderr).toBe(0);
 for(const row of fixture.rows){
  expect(rustManifestObservableV1(row.before,row.after,tables),row.id+": "+row.why).toBe(row.observable);
  expect(oracle[row.id],row.id+" oracle").toBe(row.observable);
 }
});

test.skipIf(toolchain===undefined)("an edit judged unobservable leaves the package the third-party `cargo metadata --no-deps` reports unchanged, and an edit of the features, the version, the name, the edition or a target changes it",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-rust-manifest-"));
 try{
  const package_=(text:string|null,name:string)=>{
   const base=join(root,name);
   for(const leaf of ["old","leaf-a","leaf-b"]){write(join(base,leaf,"Cargo.toml"),"[package]\nname=\""+leaf+"\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n");write(join(base,leaf,"src/lib.rs"),"");}
   write(join(base,"c/src/lib.rs"),"");write(join(base,"c/src/other.rs"),"");
   write(join(base,"c/Cargo.toml"),"[workspace]\n"+(text??""));
   const run=spawnSync(toolchain!,["metadata","--no-deps","--offline","--format-version","1","--manifest-path",join(base,"c/Cargo.toml")],{encoding:"utf8",env:tools});
   expect(run.status,name+": "+run.stderr).toBe(0);
   const row=(JSON.parse(run.stdout) as {packages:{name:string;version:string;edition:string;features:unknown;links:unknown;targets:{name:string;kind:string[];crate_types:string[];src_path:string}[]}[]}).packages[0]!;
   return JSON.stringify({name:row.name,version:row.version,edition:row.edition,features:row.features,links:row.links,targets:row.targets.map(target=>({name:target.name,kind:target.kind,crate_types:target.crate_types,src:target.src_path.split(name)[1]}))});
  };
  for(const row of fixture.rows.filter(item=>item.cargo)){
   const before=package_(row.before,"before-"+row.id),after=package_(row.after,"after-"+row.id);
   if(!row.observable)expect(after,row.id).toBe(before);
   if(row.metadataDiffers){expect(after,row.id).not.toBe(before);expect(row.observable,row.id).toBe(true);}
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a manifest edit confined to path dependencies checks the crate alone, any other manifest edit every dependent, in the classification and in the scope",()=>{
 const index={byDirectory:new Map([["a","a"],["b","b"],["c","c"],["d","d"],["old","old"]]),dependencies:new Map([["a",["old"]],["b",["a"]],["c",["b"]],["d",[]],["old",[]]])};
 const graph=rustGraphOfIndexV1(index as never);
 const pick=(id:string)=>fixture.rows.find(row=>row.id===id)!;
 const scope=(id:string)=>{
  const row=pick(id),changes=rustClassifyV1({graph,paths:["a/Cargo.toml"],before:()=>encoder.encode(row.before??""),after:()=>encoder.encode(row.after??""),items:()=>[]});
  return {changes,scope:rustScopeV1(graph,changes,{text:()=>"",items:()=>[],globs:()=>[]})};
 };
 const swapped=scope("facade-to-leaves");
 expect(swapped.changes.map(change=>[change.crate,change.bodyOnly,change.resolved])).toEqual([["a",true,true]]);
 expect(swapped.scope.touched).toEqual(["a"]);
 expect(swapped.scope.dependents).toEqual([]);
 expect(swapped.scope.mode).toBe("touched");
 const features=scope("features-table-changed");
 expect(features.changes.map(change=>[change.crate,change.bodyOnly,change.resolved])).toEqual([["a",false,false]]);
 expect(features.scope.dependents.map(row=>row.crate)).toEqual(["b","c"]);
 expect(features.scope.mode).toBe("closure");
});
