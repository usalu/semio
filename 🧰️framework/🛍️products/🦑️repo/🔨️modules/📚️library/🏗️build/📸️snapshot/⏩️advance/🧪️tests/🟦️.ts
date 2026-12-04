import {expect,test} from "bun:test";
import {snapshotCutV1} from "../../🧊️frozen/🟦️.ts";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotAcquireV1,snapshotAdvanceV1,snapshotArgumentPathsV1,snapshotBasePathsV1,snapshotInClosureV1,snapshotRefreshLaneV1,snapshotWithBaseLockV1,type SnapshotAdvancePortsV1} from "../🟦️.ts";
import {snapshotDueV1,snapshotRunV1,snapshotTakeLaneV1,validateSnapshotReceiptV1} from "../../🟦️.ts";
import {snapshotPlanRootsV1} from "../../📌️read/🟦️.ts";
import digestRuns from "./digest-run.vectors.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import cargoInputs from "./🔣️cargo-inputs.json" with {type:"json"};
import staleInputs from "./🔣️stale-inputs.json" with {type:"json"};
import materialization from "./materialization.vectors.json" with {type:"json"};
import materializationLinks from "./materialization-links.vectors.json" with {type:"json"};
import {snapshotDoorRequestV1} from "../../🚪️door/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-adv-")),store=join(directory,"store");try{mkdirSync(store,{recursive:true});await storeGateV1.settle(store);await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
let liveRoot="";
const shaOf=(path:string):string=>{try{return createHash("sha256").update(readFileSync(join(liveRoot,path))).digest("hex");}catch{return "0".repeat(64);}};
const segment=(store:string)=>join(store,"v1","origins","g1-test","segments","000000000001.jsonl");
const event=(store:string,atMs:number,path:string,operation="put",sha=shaOf(path))=>{mkdirSync(dirname(segment(store)),{recursive:true});appendFileSync(segment(store),JSON.stringify({version:1,hlc:`${atMs}-000000-g1-test`,operation,path,sha256:sha,bytes:1,executable:false})+"\n");};
const live=(directory:string)=>{
 const root=join(directory,"live");liveRoot=root;
 write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"🧰️framework/a/y.ts","export const y=2;\n");write(root,"🧰️framework/target/junk.rs","junk");
 write(root,"✏️s/Cargo.toml","[workspace]\n");write(root,"✏️s/🔌️plugins/big.rs","heavy");write(root,"package.json","{}");
 return root;
};
const ports=(directory:string,extra:Partial<SnapshotAdvancePortsV1>={}):SnapshotAdvancePortsV1&{store:string}=>({base:join(directory,"base"),store:join(directory,"store"),heavyMembers:["🔌️plugins"],link:async()=>{},sleep:async()=>{},...extra}) as never;
const oracle=(root:string,paths:readonly string[]):string=>spawnSync("python3",["-I","-c","import hashlib,sys\nrows=sorted((p,hashlib.sha256(open(sys.argv[1]+'/'+p,'rb').read()).hexdigest()) for p in sys.argv[2:])\nh=hashlib.sha256()\nfor p,d in rows: h.update((p+'\\0'+d+'\\n').encode())\nprint('sha256:'+h.hexdigest())",root,...paths],{encoding:"utf8"}).stdout.trim();
const all=["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"];
const acquire=(root:string,lane:string,options:SnapshotAdvancePortsV1&{store:string},mode:"root"|"digest"="root",build=true)=>snapshotAcquireV1({root,lane,mode,base:options.base!,build},options);

test("the first acquire verifies the whole closure (via listing); the next one reads only the journal and copies only what the journal names",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 expect(first.via).toBe("listing");expect(first.generation).toBe(1);expect(first.digest).toBe(oracle(root,all));
 const quiet=(await acquire(root,"h95",options))!;
 expect([quiet.via,quiet.generation,quiet.copied,quiet.rounds,quiet.digest]).toEqual(["journal",1,0,1,first.digest]);
 write(root,"🧰️framework/a/x.ts","export const x=99;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");
 const next=(await acquire(root,"h95",options))!;
 expect([next.via,next.generation,next.copied,next.consistent]).toEqual(["journal",2,1,true]);
 expect(read(next.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=99;\n");
 expect(next.digest).toBe(oracle(root,all));
 expect(validateSnapshotReceiptV1(next)).toEqual([]);
}));

test("a reused lane restores missing files and subtrees before admitting its manifest",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 rmSync(join(first.snapshotRoot,"🧰️framework/a"),{recursive:true});
 rmSync(join(first.snapshotRoot,"package.json"));
 const restored=(await acquire(root,"h95",options))!;
 expect(restored.consistent).toBe(true);expect(restored.digest).toBe(first.digest);
 for(const path of all)expect(read(restored.snapshotRoot,path)).toBe(read(root,path));
 expect(snapshotCutV1(options.base!,"h95").hashes.has("🧰️framework/a/x.ts")).toBe(true);
}));

test("a missing source in the base refuses a refresh and an acquire repairs the persistent generation",scratch(async directory=>{
 const root=live(directory),options=ports(directory),file="🧰️framework/a/x.ts";
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 rmSync(join(first.snapshotRoot,file));rmSync(join(snapshotBasePathsV1(options.base!).directory,file));
 await expect(snapshotRefreshLaneV1({base:options.base!,lane:"h95",generation:first.generation!},options)).rejects.toThrow("Source snapshot copy incomplete");
 expect(existsSync(join(options.base!,"h95.lane.json"))).toBe(false);
 expect(JSON.parse(read(options.base!,"h95."+policy.storage.manifestFile)).open).toBe(true);
 const restored=(await acquire(root,"h95",options))!;
 expect(restored.consistent).toBe(true);
 expect(restored.generation).toBeGreaterThan(first.generation!);
 expect(read(restored.snapshotRoot,file)).toBe(read(root,file));
 expect(restored.digest).toBe(oracle(restored.snapshotRoot,all));
 expect(restored.digest).toBe(first.digest);
}));

for(const row of materialization)test(row.name,scratch(async directory=>{
 const root=live(directory),options=ports(directory),file=all[2]!;
 write(root,file,row.current);
 event(options.store,1,"seed.rs");
 const original=(await acquire(root,"integrity",options))!;
 const paths=snapshotBasePathsV1(options.base!);
 if(row.damageBase)write(paths.directory,file,row.old);
 write(original.snapshotRoot,file,row.old);
 const repaired=(await acquire(root,"integrity",{...options,fresh:row.fresh}))!;
 expect(read(paths.directory,file)).toBe(row.current);
 expect(read(repaired.snapshotRoot,file)).toBe(row.current);
 expect(repaired.consistent).toBe(true);
 expect(repaired.digest).toBe(original.digest);
 expect(repaired.digest).toBe(oracle(repaired.snapshotRoot,all));
}));

for(const row of materializationLinks.cases)test(row.name,scratch(async directory=>{
 const {link,expected,stale}=materializationLinks,root=live(directory),options=ports(directory);
 symlinkSync(join(root,expected),join(root,link));
 event(options.store,1,"seed.rs");
 const original=(await acquire(root,"integrity",options))!;
 const base=snapshotBasePathsV1(options.base!).directory;
 for(const location of [original.snapshotRoot,...row.damageBase?[base]:[]]){
  rmSync(join(location,link));symlinkSync(join(location,stale),join(location,link));
 }
 const repaired=(await acquire(root,"integrity",{...options,fresh:row.fresh}))!;
 const checked=spawnSync("python3",["-I","-c","import os,sys; print(os.readlink(sys.argv[1]))",join(repaired.snapshotRoot,link)],{encoding:"utf8"});
 expect(checked.status).toBe(0);
 expect(checked.stdout.trim()).toBe(join(repaired.snapshotRoot,expected));
 expect(readlinkSync(join(base,link))).toBe(join(base,expected));
 expect(repaired.consistent).toBe(true);
 expect(repaired.digest).toBe(original.digest);
}));

test("repairing a damaged base captures the current source of each missing entry and leaves other held lanes intact",scratch(async directory=>{
 const root=live(directory),options=ports(directory),paths=snapshotBasePathsV1(options.base!),changed=all[2]!,deleted=all[3]!;
 event(options.store,1,"seed.rs");
 const held=(await acquire(root,"held",options))!;
 const ownership=await snapshotTakeLaneV1(options.base!,"held");
 try{
  expect(ownership.lane).toBe("held");
  rmSync(join(paths.directory,changed));rmSync(join(paths.directory,deleted));
  write(root,changed,"current bytes");
  rmSync(join(root,deleted));
  const repaired=(await acquire(root,"new",options,"digest",false))!;
  expect(read(repaired.snapshotRoot,changed)).toBe("current bytes");
  expect(existsSync(join(repaired.snapshotRoot,deleted))).toBe(false);
  expect(repaired.digest).toBe(oracle(root,all.filter(path=>path!==deleted)));
  expect(read(held.snapshotRoot,changed)).not.toBe("current bytes");
  expect(existsSync(join(held.snapshotRoot,deleted))).toBe(true);
 }finally{ownership.release();}
}));

test("interrupted journal publication forces a complete recovery across every lane",scratch(async directory=>{
 const root=live(directory),options=ports(directory),paths=snapshotBasePathsV1(options.base!),file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"one",options);await acquire(root,"two",options);
 write(root,file,"after");event(options.store,Date.now(),file);
 await expect(acquire(root,"one",{...options,afterCopy:()=>{throw Error("interrupt journal");}})).rejects.toThrow("interrupt journal");
 expect(JSON.parse(readFileSync(paths.state,"utf8")).updating).toBe(true);
 const restored=(await acquire(root,"two",options))!;
 expect(restored.via).toBe("listing");expect(restored.consistent).toBe(true);
 expect(restored.digest).toBe(oracle(root,all));
 expect(read(restored.snapshotRoot,file)).toBe("after");
 expect(JSON.parse(readFileSync(paths.state,"utf8")).updating).toBeUndefined();
 expect(read((await acquire(root,"one",options))!.snapshotRoot,file)).toBe("after");
}));

test("an interrupted refresh leaves no sealed donor or old generation and retries from the exact base",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!,file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"one",options);write(root,file,"changed");event(options.store,Date.now(),file);
 await expect(acquire(root,"one",{...options,link:async()=>{throw Error("interrupt lane publish");}})).rejects.toThrow("interrupt lane publish");
 expect(existsSync(join(base,"one.lane.json"))).toBe(false);
 expect(JSON.parse(read(base,"one."+policy.storage.manifestFile)).open).toBe(true);
 const recovered=(await acquire(root,"one",options))!;
 expect(read(recovered.snapshotRoot,file)).toBe("changed");expect(recovered.digest).toBe(oracle(root,all));
 expect(snapshotCutV1(base,"one").hashes.has(file)).toBe(true);
}));

test("a missing generation in the journal rebuilds the lane before publishing its new digest",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!,file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"lagged",options);
 write(root,file,"after");event(options.store,Date.now(),file);
 const latest=(await acquire(root,"advanced",options))!;
 const changelog=snapshotBasePathsV1(base).changelog;
 writeFileSync(changelog,readFileSync(changelog,"utf8").split("\n").filter(line=>line&&JSON.parse(line).g!==latest.generation).join("\n")+"\n");
 if(latest.generation===undefined)throw Error("expected journal generation");
 const refreshed=await snapshotRefreshLaneV1({base,lane:"lagged",generation:latest.generation},options);
 expect(refreshed.whole).toBe(true);
 expect(read(refreshed.directory,file)).toBe("after");
 expect(latest.digest).toBe(oracle(root,all));
}));

test("a warm acquire does not list the closure: it touches only the journal's paths (a live file changed without a journal event stays unseen until a full verification)",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 write(root,"🧰️framework/a/y.ts","export const y=222;\n");
 const unseen=(await acquire(root,"h95",options))!;
 expect(unseen.digest).toBe(first.digest);expect(read(unseen.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=2;\n");
 const fresh=(await snapshotAcquireV1({root,lane:"h95",mode:"root",base:options.base!,build:true},{...options,fresh:true}))!;
 expect([fresh.via,fresh.generation]).toEqual(["listing",2]);expect(read(fresh.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=222;\n");
}));

test("paths named on the command line are verified against the live tree whatever the journal says",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");await acquire(root,"h95",options);
 write(root,"🧰️framework/a/x.ts","export const x=5;\n");
 const named=(await acquire(root,"h95",{...options,extraPaths:snapshotArgumentPathsV1(root,join(root,"🧰️framework"),["test-file","a/x.ts","--flag","nothing.ts"])}))!;
 expect(read(named.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=5;\n");
 expect(snapshotArgumentPathsV1(root,root,["🧰️framework/a/y.ts","/etc/hosts","../x"])).toEqual(["🧰️framework/a/y.ts"]);
}));

test("the selected Cargo manifest refreshes modified, added and deleted sources before the journal arrives",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 for(const [path,bytes] of Object.entries(cargoInputs.before))write(root,path,bytes);
 event(options.store,1,"seed.rs");
 await acquire(root,"cargo-inputs",options);
 for(const [path,bytes] of Object.entries(cargoInputs.after))write(root,path,bytes);
 rmSync(join(root,cargoInputs.removed));
 write(root,cargoInputs.ignored,"ignored");
 const argumentsFor=(...args:string[])=>snapshotDoorRequestV1(root,["repo","cargo","--","test",...args],["cargo"],{},"root","",root);
 const selected=argumentsFor("--manifest-path",cargoInputs.manifest);
 const attached=argumentsFor("--manifest-path="+cargoInputs.manifest);
 expect(selected.extraDirectories).toEqual([cargoInputs.scope]);
 expect(attached.extraDirectories).toEqual([cargoInputs.scope]);
 const fromWorkspace=snapshotDoorRequestV1(root,["repo","cargo","--","test"],["cargo"],{},"root","",join(root,cargoInputs.scope));
 expect(fromWorkspace.extraDirectories).toEqual([cargoInputs.scope]);
 const next=(await acquire(root,"cargo-inputs",{...options,extraDirectories:fromWorkspace.extraDirectories}))!;
 expect(next.via).toBe("journal");
 expect(next.digest).toBe(oracle(root,[...all,cargoInputs.manifest,...Object.keys(cargoInputs.after)]));
 for(const [path,bytes] of Object.entries(cargoInputs.after))expect(read(next.snapshotRoot,path)).toBe(bytes);
 for(const path of [cargoInputs.removed,cargoInputs.ignored])expect(existsSync(join(next.snapshotRoot,path))).toBe(false);
 const broad=argumentsFor("--manifest-path","✏️s/Cargo.toml");
 const verified=(await acquire(root,"cargo-inputs",{...options,extraDirectories:broad.extraDirectories}))!;
 expect(verified.digest).toBe(next.digest);
 expect(existsSync(join(verified.snapshotRoot,"✏️s/🔌️plugins/big.rs"))).toBe(false);
 const outside=join(directory,"outside"),linked="✏️s/linked";
 write(outside,"Cargo.toml",(cargoInputs.before as Record<string,string>)[cargoInputs.manifest]);
 symlinkSync(outside,join(root,linked),"junction");
 const refused=argumentsFor("--manifest-path",linked+"/Cargo.toml");
 expect(refused.extraDirectories).toBeUndefined();
 expect(refused.extraPaths).toEqual([]);
}));

test("the sources a test file reads at run time (oracle, cases, schema) are verified against the live tree although the journal is silent, and files outside its scope stay as the journal left them",scratch(async directory=>{
 const root=live(directory),options=ports(directory),lane="stale-inputs",kept=(staleInputs.before as Record<string,string>)[staleInputs.unchanged]!;
 for(const [path,bytes] of Object.entries(staleInputs.before))write(root,path,bytes);
 event(options.store,1,"seed.rs");
 await acquire(root,lane,options);
 for(const [path,bytes] of Object.entries(staleInputs.after))write(root,path,bytes);
 rmSync(join(root,staleInputs.removed));
 const silent=(await acquire(root,lane,options))!;
 for(const path of Object.keys(staleInputs.after))expect(existsSync(join(silent.snapshotRoot,path))?read(silent.snapshotRoot,path):undefined).not.toBe((staleInputs.after as Record<string,string>)[path]);
 const named=snapshotDoorRequestV1(root,["repo","test-file",staleInputs.test],["test-file"],{},"root","",root);
 expect(named.extraDirectories).toEqual([staleInputs.scope]);
 const next=(await acquire(root,lane,{...options,extraPaths:named.extraPaths,extraDirectories:named.extraDirectories}))!;
 expect(next.via).toBe("journal");
 for(const [path,bytes] of Object.entries(staleInputs.after))if(path!==staleInputs.unchanged)expect(read(next.snapshotRoot,path)).toBe(bytes);
 expect(existsSync(join(next.snapshotRoot,staleInputs.removed))).toBe(false);
 expect(read(next.snapshotRoot,staleInputs.unchanged)).toBe(kept);
 const inside=Object.keys(staleInputs.before).filter(path=>path!==staleInputs.unchanged&&path!==staleInputs.removed).concat(["🧰️framework/m/new.py"]);
 const held=snapshotCutV1(options.base!,lane);
 for(const path of inside)expect(held.hashes.get(path)).toBe(createHash("sha256").update(readFileSync(join(root,path))).digest("hex"));
 expect(next.digest).not.toBe(silent.digest);
 expect(validateSnapshotReceiptV1(next)).toEqual([]);
}));

test("generation pin: a lane root does not move while the persistent snapshot advances; the next acquire of that lane picks the new generation; lanes pin independently",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const one=(await acquire(root,"lane-a",options))!;
 const digest=(await acquire(root,"digest-a",options,"digest",false))!;
 expect([digest.generation,digest.digest]).toEqual([one.generation,one.digest]);
 const cutA=snapshotCutV1(options.base!,"lane-a");
 const path="🧰️framework/a/x.ts";
 expect(cutA.hashes.get(path)).toBe(createHash("sha256").update("export const x=1;\n").digest("hex"));
 write(root,"🧰️framework/a/x.ts","export const x=7;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");
 const other=(await acquire(root,"lane-b",options))!;
 expect(read(one.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=1;\n");
 expect(read(other.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=7;\n");
 expect([one.generation,other.generation]).toEqual([1,2]);
 expect(snapshotCutV1(options.base!,"lane-a").hashes.get(path)).toBe(cutA.hashes.get(path));
 expect(snapshotCutV1(options.base!,"digest-a").hashes.get(path)).toBe(cutA.hashes.get(path));
 expect(read(digest.snapshotRoot,path)).toBe("export const x=1;\n");
 expect(digest.digest).toBe(oracle(digest.snapshotRoot,all));
 expect(()=>snapshotCutV1(options.base!,"unbound")).toThrow("Closed snapshot manifest required");
 expect(snapshotCutV1(options.base!,"lane-b").hashes.get(path)).not.toBe(cutA.hashes.get(path));
 const again=(await acquire(root,"lane-a",options))!;
 expect([again.generation,again.copied]).toEqual([2,1]);expect(read(again.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=7;\n");
}));

test("deletions, creations and files outside the closure",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");await acquire(root,"h95",options);
 rmSync(join(root,"🧰️framework/a/y.ts"));write(root,"🧰️framework/a/z.ts","z");write(root,"🧰️framework/target/more.rs","m");write(root,"✏️s/🔌️plugins/new.rs","n");
 for(const [path,op] of [["🧰️framework/a/y.ts","delete"],["🧰️framework/a/z.ts","put"],["🧰️framework/target/more.rs","put"],["✏️s/🔌️plugins/new.rs","put"]] as const)event(options.store,Date.now(),path,op);
 const next=(await acquire(root,"h95",options))!;
 expect(existsSync(join(next.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(false);
 expect(read(next.snapshotRoot,"🧰️framework/a/z.ts")).toBe("z");
 expect(existsSync(join(next.snapshotRoot,"🧰️framework/target/more.rs"))).toBe(false);
 expect(existsSync(join(next.snapshotRoot,"✏️s/🔌️plugins/new.rs"))).toBe(false);
 expect(next.digest).toBe(oracle(root,["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/z.ts"]));
 expect(snapshotInClosureV1("🧰️framework/target/a.rs",["🔌️plugins"])).toBe(false);
 expect(snapshotInClosureV1("✏️s/🔌️plugins/a.rs",["🔌️plugins"])).toBe(false);
 expect(snapshotInClosureV1("✏️s/a/Cargo.toml",["🔌️plugins"])).toBe(true);
 expect(snapshotInClosureV1("package.json",[])).toBe(true);
}));

test("an edit while a journal path is copied is never torn: it is recopied and the cut ends consistent with the journal",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");await acquire(root,"h95",options);
 write(root,"🧰️framework/a/x.ts","export const x=10;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");
 let fired=false;
 const next=(await acquire(root,"h95",{...options,afterCopy:()=>{if(!fired){fired=true;write(root,"🧰️framework/a/x.ts","export const x=11111;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");}}}))!;
 expect(fired).toBe(true);expect(next.consistent).toBe(true);
 expect(read(next.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=11111;\n");
 expect(next.digest).toBe(oracle(root,all));
}));

test("a lane that fell behind the (compacted) generation log is cloned whole in one directory clone; a small full verification stays incremental",scratch(async directory=>{
 const root=live(directory),options=ports(directory),short={...policy,incremental:{...policy.incremental,changelogKeep:2}} as never;
 event(options.store,1,"seed.rs");
 const one=(await snapshotAcquireV1({root,lane:"lane-a",mode:"root",base:options.base!,build:true},options,short))!;
 for(const index of [0,1,2]){write(root,"🧰️framework/a/x.ts",`export const x=${index+20};\n`);event(options.store,Date.now(),"🧰️framework/a/x.ts");await snapshotAcquireV1({root,lane:"lane-b",mode:"root",base:options.base!,build:true},options,short);}
 const paths=snapshotBasePathsV1(options.base!,short);
 expect(readFileSync(paths.changelog,"utf8").trim().split("\n").length).toBe(2);
 const progress:Array<[string,number,string]>=[],cloning=(lane:string,files:number,reason:string)=>{progress.push([lane,files,reason]);};
 const behind=await snapshotRefreshLaneV1({base:options.base!,lane:"lane-a",generation:4},{...options,liveRoot:root,cloning},short);
 expect(behind.whole).toBe(true);expect(read(one.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=22;\n");
 expect(progress).toEqual([["lane-a",one.files,"history-expired"]]);
 write(root,"🧰️framework/a/y.ts","export const y=44;\n");
 await snapshotAcquireV1({root,lane:"lane-b",mode:"root",base:options.base!,build:true},{...options,fresh:true},short);
 const step=await snapshotRefreshLaneV1({base:options.base!,lane:"lane-a",generation:5},{...options,liveRoot:root,cloning},short);
 expect(progress).toEqual([["lane-a",one.files,"history-expired"]]);
 expect([step.whole,step.copied]).toEqual([false,1]);expect(read(one.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=44;\n");
}));

test("cancelling a whole clone forwards the signal and leaves no usable partial lane",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!,lane="cancelled",partial=join(base,lane);
 const sealed=(await acquire(root,"seed",options))!;
 const control=new AbortController(),reason=Error("cancel directory clone"),request={base,lane,generation:sealed.generation!};
 let signal:AbortSignal|undefined,leased=false;
 await expect(snapshotRefreshLaneV1(request,{...options,signal:control.signal,clone:async(_source,target,forwarded)=>{
  signal=forwarded;
  write(target,"partial","work in progress");
  control.abort(reason);
  await Promise.resolve();
  leased=existsSync(join(base,lane+".lock"));
  forwarded?.throwIfAborted();
 }})).rejects.toBe(reason);
 expect(signal).toBe(control.signal);
 expect(leased).toBe(true);
 expect(existsSync(partial)).toBe(false);
 expect(existsSync(join(base,lane+".lane.json"))).toBe(false);
 expect(existsSync(join(base,lane+".lock"))).toBe(false);
 const retry=await snapshotRefreshLaneV1(request,{...options,liveRoot:root});
 expect(retry.whole).toBe(true);
 expect(read(retry.directory,"🧰️framework/a/x.ts")).toBe("export const x=1;\n");
}));

test("links of the base are rebound to the lane root in a whole clone and in an incremental copy, and the digest does not depend on where the snapshot lives",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 symlinkSync(join(root,"🧰️framework/a/x.ts"),join(root,"🧰️framework/a/link.ts"));
 event(options.store,1,"seed.rs");
 const one=(await acquire(root,"lane-a",options))!;
 expect(readlinkSync(join(one.snapshotRoot,"🧰️framework/a/link.ts"))).toBe(join(one.snapshotRoot,"🧰️framework/a/x.ts"));
 const moved=ports(join(directory,"elsewhere"));mkdirSync(join(directory,"elsewhere"),{recursive:true});
 const two=(await snapshotAcquireV1({root,lane:"lane-z",mode:"root",base:join(directory,"elsewhere","other"),build:true},{...moved,base:join(directory,"elsewhere","other"),store:options.store}))!;
 expect(two.digest).toBe(one.digest);
 symlinkSync(join(root,"🧰️framework/a/y.ts"),join(root,"🧰️framework/a/link2.ts"));event(options.store,Date.now(),"🧰️framework/a/link2.ts");
 const next=(await acquire(root,"lane-a",options))!;
 expect(readlinkSync(join(next.snapshotRoot,"🧰️framework/a/link2.ts"))).toBe(join(next.snapshotRoot,"🧰️framework/a/y.ts"));
}));

test("a full verification is due after the declared minutes and finds an edit whose journal event was lost",scratch(async directory=>{
 const root=live(directory),options=ports(directory);let clock=Date.now();
 event(options.store,1,"seed.rs");await acquire(root,"h95",{...options,now:()=>clock});
 write(root,"🧰️framework/a/x.ts","export const x=31;\n");
 clock+=31*60_000;
 const next=(await acquire(root,"h95",{...options,now:()=>clock}))!;
 expect(next.via).toBe("listing");expect(read(next.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=31;\n");
}));

test("digest mode refuses a missing persistent snapshot and reuses an already pinned lane",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 expect(await acquire(root,"h95",options,"digest",false)).toBeUndefined();
 const built=(await acquire(root,"h95",options,"root",true))!;
 const report=(await acquire(root,"h95",options,"digest",false))!;
 expect(report.digest).toBe(built.digest);expect(report.copied).toBe(0);expect(report.snapshotRoot).toBe(built.snapshotRoot);
 expect(report.snapshotRoot).not.toBe(snapshotBasePathsV1(options.base!).directory);
}));


test("journal-backed default and explicit digest commands give graph planning their leased source lane",scratch(async directory=>{
 const root=live(directory),options=ports(directory),operation=["run","demo:dev"];
 event(options.store,1,"seed.rs");
 await acquire(root,"seed-run",options);
 for(const [index,row] of digestRuns.entries()){
  const language=index%2===0?"en":"de",notices:string[]=[];
  const environment:NodeJS.ProcessEnv={...row.environment,SEMIO_LANGUAGE:language};
  const mode=snapshotDueV1(operation,environment);
  expect(mode,row.lane).toBe("digest");
  const outcome=await snapshotRunV1({root,cwd:root,operation,mode:mode!,entry:join(root,"repo.mjs"),arguments:[],environment,lane:row.lane},{...options,notice:line=>{notices.push(line);}});
  if(outcome.kind!=="inline"||!outcome.finish||!outcome.receipt)throw Error("Digest command must retain its admitted source lane: "+notices.join("; "));
  const receipt=outcome.receipt,lock=join(options.base!,row.lane+".lock");
  try{
   expect(receipt.snapshotRoot).toBe(join(options.base!,row.lane));
   expect(receipt.copied).toBeGreaterThan(0);
   expect(notices).toContain(language==="en"?`Cloning ${receipt.files} source snapshot entries into lane ${row.lane}: lane pin missing or invalid.`:`Klone ${receipt.files} Einträge der Quelltext-Momentaufnahme in Lane ${row.lane}: Lane-Markierung fehlt oder ist ungültig.`);
   expect(receipt.digest).toBe(oracle(receipt.snapshotRoot,all));
   expect(existsSync(lock)).toBe(true);
   expect(await snapshotPlanRootsV1(environment,root)).toEqual({root,snapshot:{root:receipt.snapshotRoot,digest:receipt.digest}});
  }finally{await outcome.finish();}
  expect(existsSync(lock)).toBe(false);
 }
}));

test("two advancers take turns on the base lock, a dead owner's lock is taken over",scratch(async directory=>{
 const base=join(directory,"base"),order:string[]=[];
 const slow=snapshotWithBaseLockV1(base,async()=>{order.push("a-in");await new Promise(done=>setTimeout(done,150));order.push("a-out");});
 await new Promise(done=>setTimeout(done,30));
 await snapshotWithBaseLockV1(base,async()=>{order.push("b");},{sleep:milliseconds=>new Promise(done=>setTimeout(done,milliseconds))});
 await slow;
 expect(order).toEqual(["a-in","a-out","b"]);
 write(join(base,"main.lock"),"owner","999999");
 let ran=false;await snapshotWithBaseLockV1(base,async()=>{ran=true;});expect(ran).toBe(true);
}));

test("advance on its own reports what it did and keeps the journal cursor across calls",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const full=await snapshotAdvanceV1({root,base:options.base!},options);
 expect(full.via).toBe("listing");
 write(root,"🧰️framework/a/x.ts","export const x=12;\n");event(options.store,Date.now()-5000,"🧰️framework/a/x.ts");
 const step=await snapshotAdvanceV1({root,base:options.base!},options);
 expect([step.via,step.changed,step.generation]).toEqual(["journal",1,2]);expect(step.lagSeconds).toBeGreaterThanOrEqual(4);
 const idle=await snapshotAdvanceV1({root,base:options.base!},options);
 expect([idle.changed,idle.generation,idle.digest]).toEqual([0,2,step.digest]);
}));

test("an event of another machine whose file has not reached this checkout yet stays pending and is applied when the file arrives, without a new event; it expires after the declared seconds",scratch(async directory=>{
 const root=live(directory),options=ports(directory);let clock=Date.now();
 event(options.store,1,"seed.rs");await acquire(root,"h95",{...options,now:()=>clock});
 const content="export const late=1;\n",sha=createHash("sha256").update(content).digest("hex");
 event(options.store,Date.now(),"🧰️framework/a/late.ts","put",sha);
 const early=(await acquire(root,"h95",{...options,now:()=>clock}))!;
 expect(early.pending).toBe(1);expect(existsSync(join(early.snapshotRoot,"🧰️framework/a/late.ts"))).toBe(false);
 write(root,"🧰️framework/a/late.ts",content);
 const arrived=(await acquire(root,"h95",{...options,now:()=>clock}))!;
 expect(arrived.pending).toBe(0);expect(read(arrived.snapshotRoot,"🧰️framework/a/late.ts")).toBe(content);
 event(options.store,Date.now(),"🧰️framework/a/never.ts","put","f".repeat(64));
 const waiting=(await acquire(root,"h95",{...options,now:()=>clock}))!;expect(waiting.pending).toBe(1);
 clock+=121_000;
 const expired=(await acquire(root,"h95",{...options,now:()=>clock}))!;expect(expired.pending).toBe(0);
}));

test("a remote delete that has not reached this checkout yet keeps the file in the snapshot (live still has it) and removes it once the delete arrives",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");await acquire(root,"h95",options);
 event(options.store,Date.now(),"🧰️framework/a/y.ts","delete");
 const early=(await acquire(root,"h95",options))!;
 expect(early.pending).toBe(1);expect(existsSync(join(early.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(true);
 rmSync(join(root,"🧰️framework/a/y.ts"));
 const late=(await acquire(root,"h95",options))!;
 expect(late.pending).toBe(0);expect(existsSync(join(late.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(false);
}));

test("a root added to the closure rule is verified whole at the next acquire, so a lane holds every root the tool closure reads",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 write(root,".storybook/main.ts","export const s=1;\n");
 const before={...policy,roots:["🧰️framework"]} as never,after={...policy,roots:["🧰️framework",".storybook"]} as never;
 const first=(await snapshotAcquireV1({root,lane:"h95",mode:"root",base:options.base!,build:true},options,before))!;
 expect(existsSync(join(first.snapshotRoot,".storybook/main.ts"))).toBe(false);
 event(options.store,Date.now(),"seed.rs");
 const second=(await snapshotAcquireV1({root,lane:"h95",mode:"root",base:options.base!,build:true},options,after))!;
 expect(second.via).toBe("listing");
 expect(read(second.snapshotRoot,".storybook/main.ts")).toBe("export const s=1;\n");
}));

test("a lane never points into the live tree: a link under a Rust root that is no longer heavy is replaced by real files",scratch(async directory=>{
 const root=live(directory),options={...ports(directory),heavyMembers:[]};
 const lane=join(directory,"base","main");mkdirSync(join(lane,"✏️s"),{recursive:true});symlinkSync(join(root,"✏️s/🔌️plugins"),join(lane,"✏️s/🔌️plugins"));
 const receipt=(await acquire(root,"thaw",options))!;
 for(const snapshot of [lane,receipt.snapshotRoot]){expect(lstatSync(join(snapshot,"✏️s/🔌️plugins")).isSymbolicLink()).toBe(false);expect(read(snapshot,"✏️s/🔌️plugins/big.rs")).toBe("heavy");}
}));

test("a journal that stopped publishing never freezes the snapshot: a live edit without any event is seen once the declared full verification interval has passed",scratch(async directory=>{
 const root=live(directory),options=ports(directory),start=Date.now(),interval=policy.incremental.fullVerifySeconds*1000;
 event(options.store,1,"seed.rs");
 await acquire(root,"h95",{...options,now:()=>start});
 write(root,"🧰️framework/a/x.ts","export const x=7;\n");
 const early=(await acquire(root,"h95",{...options,now:()=>start+interval-1000}))!;
 expect([early.via,read(early.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["journal","export const x=1;\n"]);
 const late=(await acquire(root,"h95",{...options,now:()=>start+interval+1000}))!;
 expect([late.via,read(late.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["listing","export const x=7;\n"]);
}));

test("a materialized Cargo roster event invalidates the journal-only acquisition before its verification deadline",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 write(root,"Cargo.toml","[workspace]\nmembers = []\n");
 write(root,"extra-crate/Cargo.toml","[package]\nname = \"extra\"\nversion = \"0.0.0\"\n");
 write(root,"extra-crate/src/lib.rs","pub fn extra() {}\n");
 event(options.store,1,"seed.rs");

 const first=(await acquire(root,"roster",options))!;
 expect(existsSync(join(first.snapshotRoot,"extra-crate/src/lib.rs"))).toBe(false);
 const updated="[workspace]\nmembers = [\"extra-crate\"]\n";
 event(options.store,2,"Cargo.toml","put",createHash("sha256").update(updated).digest("hex"));
 const pending=(await acquire(root,"roster",options))!;
 expect(pending.via).toBe("journal");
 expect(pending.pending).toBe(1);
 write(root,"Cargo.toml",updated);
 const second=(await acquire(root,"roster",options))!;
 expect(second.via).toBe("listing");
 expect(second.consistent).toBe(true);
 expect(read(second.snapshotRoot,"extra-crate/src/lib.rs")).toBe("pub fn extra() {}\n");
 write(root,"Cargo.toml",updated+"# root annotations without a roster change\n");
 event(options.store,3,"Cargo.toml");
 const third=(await acquire(root,"roster",options))!;
 expect(third.via).toBe("journal");
 expect(read(third.snapshotRoot,"Cargo.toml")).toContain("# root annotations");

}));

test("an invalid lane pin rebuilds from the verified base",scratch(async directory=>{
 const root=live(directory),options=ports(directory),path="🧰️framework/a/x.ts";
 const first=(await acquire(root,"invalid-pin",options))!;
 const pin=first.snapshotRoot+".lane.json";
 for(const value of [null,{generation:"1"},{generation:0},{generation:first.generation!+1}]){
  write(first.snapshotRoot,path,"stale lane");
  writeFileSync(pin,JSON.stringify(value));
  const recovered=(await acquire(root,"invalid-pin",options))!;
  expect(read(recovered.snapshotRoot,path)).toBe(read(root,path));
  expect(oracle(recovered.snapshotRoot,all)).toBe(recovered.digest);
 }
}));

test("journal and lane replace a leaf with a subtree and a subtree with a leaf",scratch(async directory=>{
 const root=live(directory),options=ports(directory),path="🧰️framework/a/x.ts",nested=path+"/inner/nested.ts";
 event(options.store,1,"seed.rs");await acquire(root,"shape",options);
 rmSync(join(root,path));write(root,nested,"nested file");
 event(options.store,2,nested);event(options.store,3,path,"delete");
 const expanded=(await acquire(root,"shape",options))!;
 expect(read(expanded.snapshotRoot,nested)).toBe("nested file");
 expect(expanded.digest).toBe(oracle(root,[...all.filter(file=>file!==path),nested]));
 rmSync(join(root,path),{recursive:true});write(root,path,"flat again");
 event(options.store,4,path);event(options.store,5,nested,"delete");
 const collapsed=(await acquire(root,"shape",options))!;
 expect(read(collapsed.snapshotRoot,path)).toBe("flat again");
 expect(collapsed.digest).toBe(oracle(root,all));
}));

test("the first journal origin after an empty capture advances its snapshot",scratch(async directory=>{
 const root=live(directory),options=ports(directory),path="🧰️framework/a/x.ts";
 await acquire(root,"first-origin",options);
 write(root,path,"first edit");event(options.store,2,path);
 const next=(await acquire(root,"first-origin",options))!;
 expect(read(next.snapshotRoot,path)).toBe("first edit");
 expect(next.digest).toBe(oracle(root,all));
}));

test("cancellation during base lease contention never enters the waiting command",scratch(async directory=>{
 const options=ports(directory),control=new AbortController(),reason=Error("cancel queued snapshot");
 let polls=0,entered=false;
 await snapshotWithBaseLockV1(options.base!,async()=>{
  const waiting={signal:control.signal,sleep:async()=>{if(++polls===1)control.abort(reason);else throw Error("cancelled command polled again");}};
  await expect(snapshotWithBaseLockV1(options.base!,async()=>{entered=true;},waiting)).rejects.toBe(reason);
 });
 expect(polls).toBe(1);expect(entered).toBe(false);
 await snapshotWithBaseLockV1(options.base!,async()=>{entered=true;});expect(entered).toBe(true);
}));
