import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {readyStubV1} from "./🧰️ready-stub.ts";
import {cargoPackageRootV1,fallbackInputSourcesV1,loadReadyNativeInputsV1,nativeInputSourcesV1,NATIVE_INPUTS_POLICY_V1,provenanceInputSourcesV1,readNativeInputsFileV1,readNativeInputsV1,nativeInputsFileV1,writeNativeInputsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};


test("the sources of a build are the dep-info prerequisites and the rerun-if-changed paths of the shared rows, and the Python oracle agrees",()=>{
 for(const row of fixture.sources)expect(nativeInputSourcesV1(row.depInfo,row.scripts),row.name).toEqual(row.expect);
 for(const row of fixture.packages)expect(cargoPackageRootV1(row.packageId)??null,row.name).toBe(row.root);
 const oracle=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️oracle.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
});

test("native inputs are read only in their closed shape",()=>{
 const good={version:1,source:"a".repeat(64),inputs:["Cargo.lock","x/src/lib.rs"],digest:"b".repeat(64)};
 expect(readNativeInputsV1(JSON.stringify(good))).toEqual(good);
 for(const bad of [{...good,extra:1},{...good,version:2},{...good,inputs:[]},{...good,inputs:["b","a"]},{...good,inputs:["a","a"]},{...good,inputs:["/abs"]},{...good,inputs:["x/../y"]},{...good,inputs:["x\\y"]},{...good,digest:"z"}])expect(readNativeInputsV1(JSON.stringify(bad)),JSON.stringify(bad)).toBeUndefined();
 expect(readNativeInputsV1("not json")).toBeUndefined();
});

test("the inputs of a fallback build come from the dep-info beside its executables, of a partition build from its provenance, and are written through the sidecar's record",async()=>{
 const root=mkdtempSync(join(tmpdir(),"native-inputs-"));
 try{
  const tree=join(root,"tree"),build=join(root,"build");
  mkdirSync(join(tree,"src"),{recursive:true});mkdirSync(join(build,"t","release"),{recursive:true});mkdirSync(join(build,"b","release","build","x-1"),{recursive:true});
  writeFileSync(join(tree,"src","lib.rs"),"fn main(){}");writeFileSync(join(tree,"Cargo.lock"),"lock");
  writeFileSync(join(build,"t","release","repo.d"),`${build}/t/release/repo: ${tree}/src/lib.rs ${tree}/Cargo.lock\n`);
  await expect(fallbackInputSourcesV1(build,["repo","repo-dispatch"],tree)).rejects.toThrow(/ \/ /u);
  writeFileSync(join(build,"b","release","repo-dispatch.d"),`${build}/t/release/repo-dispatch: ${tree}/src/lib.rs /home/.cargo/registry/serde/lib.rs\n`);
  const sources=await fallbackInputSourcesV1(build,["repo","repo-dispatch"],tree);
  expect(sources).toEqual([`${tree}/Cargo.lock`,`${tree}/src/lib.rs`,"/home/.cargo/registry/serde/lib.rs"].sort());
  writeFileSync(join(build,"b","release","build","x-1","output"),"cargo:rerun-if-changed=src/lib.rs\ncargo:rerun-if-changed=assets/a.json\n");
  const provenance={units:[{message:{},observedAtMs:1,inputs:[],artifacts:[],depInfo:[{path:"x.d",sha256:"0".repeat(64),baseDirectory:tree,sources:["Cargo.lock"],checksums:[]},{path:"y.d",sha256:"0".repeat(64),baseDirectory:null,sources:["ignored.rs"],checksums:[]}]}],buildScripts:[{reason:"build-script-executed",package_id:`path+file://${tree}#x@0.1.0`,out_dir:join(build,"b","release","build","x-1","out")},{package_id:"registry+https://example.invalid#y@1.0.0",out_dir:"/elsewhere/out"}]};
  const read:string[]=[];
  expect(await provenanceInputSourcesV1(provenance,async path=>{read.push(path);return readFileSync(path,"utf8");})).toEqual([`${tree}/Cargo.lock`,`${tree}/assets/a.json`,`${tree}/src/lib.rs`]);
  expect(read).toEqual([join(build,"b","release","build","x-1","output")]);
  const source="c".repeat(64),binary=join(root,"out","repo"),file=nativeInputsFileV1(binary,"e".repeat(64)),written=await writeNativeInputsV1({root:tree,source,sources,file,ready:readyStubV1});
  expect(written).toBe(join(root,NATIVE_INPUTS_POLICY_V1.directory,"e".repeat(64)+".json"));
  expect(await readNativeInputsFileV1(binary,"e".repeat(64))).toEqual(readNativeInputsV1(readFileSync(file,"utf8")));
  expect(await readNativeInputsFileV1(binary,"f".repeat(64))).toBeUndefined();
  const inputs=readNativeInputsV1(readFileSync(written!,"utf8"))!;
  expect([inputs.source,inputs.inputs,inputs.digest]).toEqual([source,["Cargo.lock","src/lib.rs"],readyStubV1.digest(tree,["Cargo.lock","src/lib.rs"])]);
  await expect(writeNativeInputsV1({root:tree,source,sources,file,ready:{...readyStubV1,record:input=>({...readyStubV1.record(input),source:"d".repeat(64)})}})).rejects.toThrow(/ \/ /u);
  const loaded=await loadReadyNativeInputsV1();
  expect(loaded===undefined||typeof loaded.digest==="function"&&typeof loaded.record==="function").toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
