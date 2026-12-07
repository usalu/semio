/** 📸️ Contract: a unit compiled from one checkout snapshot is the same cache entry in every other snapshot and in the live tree whenever its inputs are byte-equal; only a crate whose bytes changed, and the crates that consume its artifact, get a new key. */
import {expect,test} from "bun:test";
import {checkoutSnapshotRootOfV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧭️place/🟦️.ts";
import {localKeyV1,portableRootsV1} from "../../🛰️fleet/🪪️identity/🟦️.ts";
import {existsSync,mkdtempSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {captureCheckoutSnapshotV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {snapshotWorkspaceV1,wrapRustcV1} from "../../📜️script.ts";
import {readLookupsV1} from "../../💾️store/🟦️.ts";
import {workspaceFrameV1} from "../../🧭️remap/🟦️.ts";
import {repositoryCargoSnapshotEnvironmentV1} from "../../../../📦️artifacts/🏗️native-build/🟦️.ts";

const live="/Users/dev/semio",environment={HOME:"/Users/dev",CARGO_HOME:"/Users/dev/.cargo",RUSTUP_HOME:"/Users/dev/.rustup"};
const snapshotA="/Users/dev/semio/.l/3f08/c/0123456789ab",snapshotB="/Users/dev/semio/.l/3f08/c/fedcba987654";

type Crate=Readonly<{name:string;relative:string;source:string;dependsOn:readonly string[]}>;
const crates:readonly Crate[]=[
 {name:"base",relative:"🧰️framework/base",source:"base-v1",dependsOn:[]},
 {name:"mid",relative:"🧰️framework/mid",source:"mid-v1",dependsOn:["base"]},
 {name:"leaf",relative:"✏️s/leaf",source:"leaf-v1",dependsOn:["mid"]},
 {name:"other",relative:"✏️s/other",source:"other-v1",dependsOn:[]},
];
const keysIn=(root:string,sources:Readonly<Record<string,string>>)=>{
 const keys=new Map<string,string>();
 for(const crate of crates){
  const cwd=root+"/"+crate.relative,snapshot=checkoutSnapshotRootOfV1(cwd),roots=portableRootsV1({cwd,workspace:snapshot??live,hints:[cwd],...environment.CARGO_HOME?{cargoHome:environment.CARGO_HOME}:{},rustupHome:environment.RUSTUP_HOME});
  const input={toolchain:"rustc 1.0",normalized:["--crate-name",crate.name,cwd+"/src/lib.rs","--remap-path-prefix="+root+"/"+crate.relative+"="+crate.name,"--out-dir",root+"/target"],sourceSha256:sources[crate.name]??crate.source,externs:crate.dependsOn.map(name=>({name,sha256:"artifact:"+(sources[name]??crates.find(row=>row.name===name)!.source)})),environment:[["CARGO_MANIFEST_DIR",cwd]] as [string,string][]};
  keys.set(crate.name,localKeyV1(input,roots));
 }
 return keys;
};

test("snapshot roots are recognised by place alone",()=>{
 expect(checkoutSnapshotRootOfV1(snapshotA+"/🧰️framework/base")).toBe(snapshotA);
 expect(checkoutSnapshotRootOfV1(snapshotA)).toBe(snapshotA);
 expect(checkoutSnapshotRootOfV1(live+"/🧰️framework/base")).toBeUndefined();
 expect(checkoutSnapshotRootOfV1("/x/.l/3f08/c/short/a")).toBeUndefined();
});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd()]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
const installed=(()=>{try{return channel===undefined?undefined:readdirSync(toolchains).find(name=>name.startsWith(channel+"-"));}catch{return undefined;}})();
const compiler=process.env.SEMIO_TEST_RUSTC??(installed===undefined?undefined:join(toolchains,installed,"bin",process.platform==="win32"?"rustc.exe":"rustc"));
(compiler!==undefined&&existsSync(compiler)?test:test.skip)("real rustc restores an unchanged unit from a second admitted snapshot",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-snapshot-rustc-"))),workspace=join(root,"live"),state=join(workspace,".cache"),cache=join(root,"cache"),output=join(root,"output"),previousCas=process.env.SEMIO_CAS_ROOT;
 const oldOut=process.stdout.write,oldErr=process.stderr.write;
 try{
  mkdirSync(join(workspace,"crates","pkg"),{recursive:true});mkdirSync(output,{recursive:true});
  writeFileSync(join(workspace,"crates","pkg","lib.rs"),"pub fn value()->u8{1}\n");
  writeFileSync(join(workspace,"crates","pkg","Cargo.toml"),"[package]\nname=\"pkg\"\nversion=\"1.0.0\"\n");
  const first=await captureCheckoutSnapshotV1({workspace,state,entries:["crates"],retention:{minimumFreeBytes:0,retained:3},environment:{SEMIO_LANGUAGE:"en"}});
  writeFileSync(join(workspace,"other"),"changed");
  const second=await captureCheckoutSnapshotV1({workspace,state,entries:["crates","other"],retention:{minimumFreeBytes:0,retained:3},environment:{SEMIO_LANGUAGE:"en"}});
  writeFileSync(join(workspace,"crates","pkg","lib.rs"),"pub fn value()->u8{2}\n");
  const third=await captureCheckoutSnapshotV1({workspace,state,entries:["crates","other"],retention:{minimumFreeBytes:0,retained:3},environment:{SEMIO_LANGUAGE:"en"}});
  const version=spawnSync(compiler!,["-vV"],{encoding:"utf8"}).stdout;
  process.env.SEMIO_CAS_ROOT=join(root,"cas");process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=(()=>true) as typeof process.stderr.write;
  for(const snapshot of [first,second,third]){
   const cwd=join(snapshot.root,"crates","pkg"),environment={...process.env,...await repositoryCargoSnapshotEnvironmentV1(snapshot.root,workspace),SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:workspace,SEMIO_UNIT_CACHE_INNER:JSON.stringify([compiler]),SEMIO_UNIT_CACHE_TOOLCHAIN:version,SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_OFFLOAD:"never",CARGO_MANIFEST_DIR:cwd,CARGO_PKG_NAME:"pkg",CARGO_PKG_VERSION:"1.0.0",RUSTC_BOOTSTRAP:"1"};
   const args=["--crate-name","pkg","--edition=2021","lib.rs","--error-format=json","--json=artifacts","--crate-type","lib","--emit=dep-info,metadata,link","-C","embed-bitcode=no","-C","metadata=12345678","-C","extra-filename=-12345678","--out-dir",output,"--remap-path-scope=object","--remap-path-prefix="+cwd+"=."];
   expect(await wrapRustcV1(args,environment,cwd)).toBe(0);
  }
  expect(readLookupsV1(cache).map(row=>row.outcome)).toEqual(["miss","local-hit","miss"]);
 }finally{process.stdout.write=oldOut;process.stderr.write=oldErr;if(previousCas===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previousCas;rmSync(root,{recursive:true,force:true});}
});

test("equal inputs give equal unit keys in two snapshots and in the live tree",()=>{
 const a=keysIn(snapshotA,{}),b=keysIn(snapshotB,{}),l=keysIn(live,{});
 for(const crate of crates){expect(a.get(crate.name)).toBe(b.get(crate.name));expect(a.get(crate.name)).toBe(l.get(crate.name));}
});

test("the build root is no key input: any layout of any checkout on any machine gives the keys of the live tree",()=>{
 const live0=keysIn(live,{}),roots=["/Users/dev/semio/.l/3f08/c/0123456789ab","/Users/dev/semio/.cache/s/0123456789ab","/home/ci/.l/9a1b/c/0123456789ab","/mnt/work/other checkout/.cache/c/fedcba987654","/tmp/x/y/z"];
 for(const root of roots){const rows=keysIn(root,{});for(const crate of crates)expect(rows.get(crate.name)).toBe(live0.get(crate.name));}
});

test("with one changed crate only it and the crates consuming its artifact get new keys",()=>{
 const before=keysIn(snapshotA,{}),after=keysIn(snapshotB,{mid:"mid-v2"});
 const changed=crates.filter(crate=>before.get(crate.name)!==after.get(crate.name)).map(crate=>crate.name).sort();
 expect(changed).toEqual(["leaf","mid"]);
});

test("retained checkout frames use the snapshot root, never the enclosing live root",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-snapshot-frame-")),workspace=join(root,"live"),state=join(workspace,".cache");
 try{
  mkdirSync(join(workspace,"crates","pkg"),{recursive:true});
  writeFileSync(join(workspace,"crates","pkg","lib.rs"),"pub fn value()->u8{1}\n");
  const first=await captureCheckoutSnapshotV1({workspace,state,entries:["crates"],retention:{minimumFreeBytes:0,retained:3},environment:{SEMIO_LANGUAGE:"en"}});
  writeFileSync(join(workspace,"other"),"changed");
  const second=await captureCheckoutSnapshotV1({workspace,state,entries:["crates","other"],retention:{minimumFreeBytes:0,retained:3},environment:{SEMIO_LANGUAGE:"en"}});
  const frame=async(snapshot:typeof first)=>{
   const cwd=join(snapshot.root,"crates","pkg"),environment={...await repositoryCargoSnapshotEnvironmentV1(snapshot.root,workspace),SEMIO_UNIT_CACHE_WORKSPACE_ROOT:workspace};
   const selected=snapshotWorkspaceV1(cwd,environment,workspace);
   expect(selected).toBe(snapshot.root);
   return workspaceFrameV1({cwd,manifest:cwd,workspace:selected,source:"lib.rs",args:["lib.rs","--remap-path-prefix="+cwd+"=."]});
  };
  const a=await frame(first),b=await frame(second);
  expect(a?.args[0]).toBe("crates/pkg/lib.rs");
  expect(b?.args[0]).toBe(a?.args[0]);
  expect(snapshotWorkspaceV1(join(first.root,"crates","pkg"),{},workspace)).toBe(workspace);
  expect(snapshotWorkspaceV1(join(first.root,"crates","pkg"),{...await repositoryCargoSnapshotEnvironmentV1(first.root,workspace),SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:"0".repeat(64)},workspace)).toBe(workspace);
 }finally{rmSync(root,{recursive:true,force:true});}
});
