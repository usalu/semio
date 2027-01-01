import {expect,test} from "bun:test";
import {snapshotCutV1} from "../../🧊️frozen/🟦️.ts";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotAcquireV1,snapshotAdvanceV1,snapshotArgumentPathsV1,snapshotBasePathsV1,snapshotBaseReaderEnterV1,snapshotBaseReadersDrainV1,snapshotBaseReadersV1,snapshotInClosureV1,snapshotRefreshLaneV1,snapshotWithBaseLockV1,type SnapshotAdvancePortsV1} from "../🟦️.ts";
import {snapshotDueV1,snapshotRunV1,validateSnapshotReceiptV1} from "../../🟦️.ts";
import {snapshotTakeLaneV1} from "../../🪨️lane-store/🟦️.ts";
import {snapshotPlanRootsV1} from "../../📌️read/🟦️.ts";
import {repoProfileV1} from "../../../⏱️profile/🟨️.mjs";
import captureProfile from "./profile.vectors.json" with {type:"json"};
import digestRuns from "./digest-run.vectors.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import cargoInputs from "./🔣️cargo-inputs.json" with {type:"json"};
import staleInputs from "./🔣️stale-inputs.json" with {type:"json"};
import materialization from "./materialization.vectors.json" with {type:"json"};
import materializationLinks from "./materialization-links.vectors.json" with {type:"json"};
import reconcile from "./reconcile.vectors.json" with {type:"json"};
import deltaLane from "./delta-lane.vectors.json" with {type:"json"};
import crashRecovery from "./crash-recovery.vectors.json" with {type:"json"};
import fullChangelog from "./full-changelog.vectors.json" with {type:"json"};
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
const ports=(directory:string,extra:Partial<SnapshotAdvancePortsV1>={}):SnapshotAdvancePortsV1&{store:string}=>({base:join(directory,"base"),store:join(directory,"store"),heavyMembers:["🔌️plugins"],link:async()=>{},sleep:async()=>{},feed:async()=>undefined,...extra}) as never;
const oracle=(root:string,paths:readonly string[]):string=>spawnSync("python3",["-I","-c","import hashlib,sys\nrows=sorted((p,hashlib.sha256(open(sys.argv[1]+'/'+p,'rb').read()).hexdigest()) for p in sys.argv[2:])\nh=hashlib.sha256()\nfor p,d in rows: h.update((p+'\\0'+d+'\\n').encode())\nprint('sha256:'+h.hexdigest())",root,...paths],{encoding:"utf8"}).stdout.trim();
const all=["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"];
const acquire=(root:string,lane:string,options:SnapshotAdvancePortsV1&{store:string},mode:"root"|"digest"="root",build=true)=>snapshotAcquireV1({root,lane,mode,base:options.base!,build},options);

test("listing changelogs preserve the threshold boundary and first full marker",scratch(async directory=>{
 const root=live(directory),options=ports(directory,{fresh:true}),limits={...policy,incremental:{...policy.incremental,fullChangelogThreshold:fullChangelog.threshold}} as never,base=options.base!;
 const first=await snapshotAdvanceV1({root,base},options,limits),paths=snapshotBasePathsV1(base);
 let rows=readFileSync(paths.changelog,"utf8").trim().split("\n").map(line=>JSON.parse(line));expect(rows.at(-1)).toEqual({g:first.generation,full:true});
 for(const [index,row] of fullChangelog.cases.entries()){
  for(const path of row.paths)write(root,path,"changed "+index+" "+path);
  const result=await snapshotAdvanceV1({root,base},options,limits);rows=readFileSync(paths.changelog,"utf8").trim().split("\n").map(line=>JSON.parse(line));const last=rows.at(-1);
  expect(result.digest).toBe(oracle(root,all));
  if(row.full)expect(last).toEqual({g:result.generation,full:true});else{expect(last.g).toBe(result.generation);expect(last.full).toBeUndefined();expect([...last.paths].sort()).toEqual([...row.paths].sort());}
 }
}));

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

test("a journal removal removes the folders the removed file leaves empty, in the persistent snapshot and in the lane root, and keeps every folder that still holds a file",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 write(root,"🧰️framework/gone/deep/only.ts","export const only=1;\n");write(root,"🧰️framework/kept/deep/one.ts","export const one=1;\n");write(root,"🧰️framework/kept/deep/two.ts","export const two=2;\n");
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h96",options))!;
 expect(existsSync(join(first.snapshotRoot,"🧰️framework/gone/deep/only.ts"))).toBe(true);
 rmSync(join(root,"🧰️framework/gone"),{recursive:true,force:true});rmSync(join(root,"🧰️framework/kept/deep/one.ts"));
 event(options.store,Date.now(),"🧰️framework/gone/deep/only.ts","delete");event(options.store,Date.now()+1,"🧰️framework/kept/deep/one.ts","delete");
 const next=(await acquire(root,"h96",options))!;
 expect(next.via).toBe("journal");
 for(const base of [next.snapshotRoot,options.base!]){
  const at=existsSync(join(base,"🧰️framework/kept/deep/two.ts"))?base:undefined;
  if(at===undefined)continue;
  expect(existsSync(join(at,"🧰️framework/gone"))).toBe(false);
  expect(existsSync(join(at,"🧰️framework/kept/deep/two.ts"))).toBe(true);
  expect(existsSync(join(at,"🧰️framework/kept/deep/one.ts"))).toBe(false);
 }
 expect(existsSync(join(next.snapshotRoot,"🧰️framework/gone"))).toBe(false);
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
 expect(JSON.parse(read(options.base!,"h95.lane.json"))).toEqual({generation:first.generation,cutGeneration:0});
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

test("interrupted journal publication is resumed from the manifest backup and the intent, and every lane recovers",scratch(async directory=>{
 const root=live(directory),options=ports(directory),paths=snapshotBasePathsV1(options.base!),file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"one",options);await acquire(root,"two",options);
 write(root,file,"after");event(options.store,Date.now(),file);
 await expect(acquire(root,"one",{...options,afterCopy:()=>{throw Error("interrupt journal");}})).rejects.toThrow("interrupt journal");
 expect(JSON.parse(readFileSync(paths.state,"utf8")).updating).toBe(true);
 const restored=(await acquire(root,"two",options))!;
 expect(restored.via).toBe("journal");expect(restored.consistent).toBe(true);
 expect(readFileSync(paths.changelog,"utf8").trim().split("\n").map(line=>JSON.parse(line) as {g:number;full?:true}).filter(row=>row.g>1&&row.full===true)).toEqual([]);
 expect(restored.digest).toBe(oracle(root,all));
 expect(read(restored.snapshotRoot,file)).toBe("after");
 expect(JSON.parse(readFileSync(paths.state,"utf8")).updating).toBeUndefined();
 expect(read((await acquire(root,"one",options))!.snapshotRoot,file)).toBe("after");
}));

test("an interrupted refresh leaves no sealed donor or old generation and retries from the exact base",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!,file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"one",options);write(root,file,"changed");event(options.store,Date.now(),file);
 await expect(acquire(root,"one",{...options,link:async()=>{throw Error("interrupt lane publish");}})).rejects.toThrow("interrupt lane publish");
 expect(JSON.parse(read(base,"one.lane.json"))).toEqual({generation:1,cutGeneration:0});
 expect(JSON.parse(read(base,"one."+policy.storage.manifestFile)).open).toBe(true);
 const clones:string[]=[];
 const recovered=(await acquire(root,"one",{...options,cloning:(_lane:string,_files:number,reason:string)=>{clones.push(reason);}}))!;
 expect(clones).toEqual([]);expect(JSON.parse(read(base,"one.lane.json"))).toEqual({generation:2,cutGeneration:2,cursor:0,verifiedAtMs:expect.any(Number)});
 expect(read(recovered.snapshotRoot,file)).toBe("changed");expect(recovered.digest).toBe(oracle(root,all));
 expect(snapshotCutV1(base,"one").hashes.has(file)).toBe(true);
}));

test("a missing generation in the journal reconciles the lane by manifest difference before publishing its new digest",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!,file=all[2]!;
 event(options.store,1,"seed.rs");await acquire(root,"lagged",options);
 write(root,file,"after");event(options.store,Date.now(),file);
 const latest=(await acquire(root,"advanced",options))!;
 const changelog=snapshotBasePathsV1(base).changelog;
 writeFileSync(changelog,readFileSync(changelog,"utf8").split("\n").filter(line=>line&&JSON.parse(line).g!==latest.generation).join("\n")+"\n");
 if(latest.generation===undefined)throw Error("expected journal generation");
 const refreshed=await snapshotRefreshLaneV1({base,lane:"lagged",generation:latest.generation},options);
 expect(refreshed.whole).toBe(false);
 expect(refreshed.copied).toBe(1);
 expect(read(refreshed.directory,file)).toBe("after");
 expect(latest.digest).toBe(oracle(root,all));
}));

test("a warm acquire does not copy the closure: a live file changed without a journal event is still seen, because the journal is witnessed by a stat scan and the receipt says so",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 write(root,"🧰️framework/a/y.ts","export const y=222;\n");
 const seen=(await acquire(root,"h95",options))!;
 expect(seen.digest).not.toBe(first.digest);expect(read(seen.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=222;\n");
 expect([seen.via,seen.witnessed,seen.missed,seen.consistent]).toEqual(["journal",true,1,true]);
 const fresh=(await snapshotAcquireV1({root,lane:"h95",mode:"root",base:options.base!,build:true},{...options,fresh:true}))!;
 expect([fresh.via,fresh.generation]).toEqual(["listing",3]);expect(read(fresh.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=222;\n");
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

test("the sources a test file reads at run time (oracle, cases, schema) are verified against the live tree although the journal is silent, as is every other file of the closure",scratch(async directory=>{
 const root=live(directory),options=ports(directory),lane="stale-inputs";
 for(const [path,bytes] of Object.entries(staleInputs.before))write(root,path,bytes);
 event(options.store,1,"seed.rs");
 await acquire(root,lane,options);
 for(const [path,bytes] of Object.entries(staleInputs.after))write(root,path,bytes);
 rmSync(join(root,staleInputs.removed));
 const silent=(await acquire(root,lane,options))!;
 for(const [path,bytes] of Object.entries(staleInputs.after))expect(read(silent.snapshotRoot,path)).toBe(bytes);
 expect(existsSync(join(silent.snapshotRoot,staleInputs.removed))).toBe(false);
 const named=snapshotDoorRequestV1(root,["repo","test-file",staleInputs.test],["test-file"],{},"root","",root);
 expect(named.extraDirectories).toEqual([staleInputs.scope]);
 const next=(await acquire(root,lane,{...options,extraPaths:named.extraPaths,extraDirectories:named.extraDirectories}))!;
 expect(next.via).toBe("journal");
 for(const [path,bytes] of Object.entries(staleInputs.after))if(path!==staleInputs.unchanged)expect(read(next.snapshotRoot,path)).toBe(bytes);
 expect(existsSync(join(next.snapshotRoot,staleInputs.removed))).toBe(false);
 expect(read(next.snapshotRoot,staleInputs.unchanged)).toBe(read(root,staleInputs.unchanged));
 const inside=Object.keys(staleInputs.before).filter(path=>path!==staleInputs.unchanged&&path!==staleInputs.removed).concat(["🧰️framework/m/new.py"]);
 const held=snapshotCutV1(options.base!,lane);
 for(const path of inside)expect(held.hashes.get(path)).toBe(createHash("sha256").update(readFileSync(join(root,path))).digest("hex"));
 expect(next.digest).toBe(silent.digest);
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
 expect(()=>snapshotCutV1(options.base!,"unbound")).toThrow("closed-snapshot-manifest-required");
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

test("a lane that fell behind the (compacted) generation log is reconciled by manifest difference without a clone; a small full verification stays incremental",scratch(async directory=>{
 const root=live(directory),options=ports(directory),short={...policy,incremental:{...policy.incremental,changelogKeep:2}} as never;
 event(options.store,1,"seed.rs");
 const one=(await snapshotAcquireV1({root,lane:"lane-a",mode:"root",base:options.base!,build:true},options,short))!;
 for(const index of [0,1,2]){write(root,"🧰️framework/a/x.ts",`export const x=${index+20};\n`);event(options.store,Date.now(),"🧰️framework/a/x.ts");await snapshotAcquireV1({root,lane:"lane-b",mode:"root",base:options.base!,build:true},options,short);}
 const paths=snapshotBasePathsV1(options.base!,short);
 expect(readFileSync(paths.changelog,"utf8").trim().split("\n").length).toBe(2);
 const progress:Array<[string,number,string]>=[],cloning=(lane:string,files:number,reason:string)=>{progress.push([lane,files,reason]);};
 const behind=await snapshotRefreshLaneV1({base:options.base!,lane:"lane-a",generation:4},{...options,liveRoot:root,cloning},short);
 expect([behind.whole,behind.copied]).toEqual([false,1]);expect(read(one.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=22;\n");
 expect(progress).toEqual([]);
 write(root,"🧰️framework/a/y.ts","export const y=44;\n");
 await snapshotAcquireV1({root,lane:"lane-b",mode:"root",base:options.base!,build:true},{...options,fresh:true},short);
 const step=await snapshotRefreshLaneV1({base:options.base!,lane:"lane-a",generation:5},{...options,liveRoot:root,cloning},short);
 expect(progress).toEqual([]);
 expect([step.whole,step.copied]).toEqual([false,1]);expect(read(one.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=44;\n");
}));

test("a lane whose log is gone is reconciled by manifest difference: only the paths of the vectors are copied or removed, untouched files keep their inode, and the tree equals an independent Python hash of the base (language-agnostic vectors)",scratch(async directory=>{
 const root=live(directory),options=ports(directory),base=options.base!;
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"cold",options))!;
 for(const [file,text] of Object.entries(reconcile.put)){write(root,file,text);event(options.store,Date.now(),file);}
 for(const file of reconcile.delete){rmSync(join(root,file),{force:true});event(options.store,Date.now(),file,"delete");}
 const latest=(await acquire(root,"other",options))!;
 const changelog=snapshotBasePathsV1(base).changelog;
 writeFileSync(changelog,"");
 const kept=lstatSync(join(first.snapshotRoot,reconcile.untouched)).ino,reasons:string[]=[];
 const result=await snapshotRefreshLaneV1({base,lane:"cold",generation:latest.generation!},{...options,liveRoot:root,cloning:(_lane:string,_files:number,reason:string)=>{reasons.push(reason);}});
 expect([result.whole,result.copied,result.removed,reasons]).toEqual([false,reconcile.copied,reconcile.removed,[]]);
 expect(lstatSync(join(result.directory,reconcile.untouched)).ino).toBe(kept);
 expect(walk(result.directory)).toEqual(walk(snapshotBasePathsV1(base).directory));
 expect(latest.digest).toBe(oracle(root,[...all,...Object.keys(reconcile.put).filter(file=>!all.includes(file))].filter(file=>!reconcile.delete.includes(file))));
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
   expect(notices).toContain(language==="en"?`Cloning ${receipt.files} source snapshot entries into lane ${row.lane}: the lane has no valid pin yet (new, pruned or interrupted clone), so it is cloned once and pinned.`:`Klone ${receipt.files} Einträge der Quelltext-Momentaufnahme in Lane ${row.lane}: die Lane hat noch keine gültige Markierung (neu, bereinigt oder abgebrochener Klon), sie wird einmal geklont und markiert.`);
   expect(receipt.digest).toBe(oracle(receipt.snapshotRoot,all));
   expect(existsSync(lock)).toBe(true);
   expect(await snapshotPlanRootsV1(environment,root)).toEqual({root:realpathSync(root),snapshot:{root:receipt.snapshotRoot,digest:receipt.digest}});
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

test("an event of another machine whose file has not reached this checkout yet stays pending and is applied when the file arrives, without a new event; it never expires and only a newer event or the arrival resolves it",scratch(async directory=>{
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
 clock+=30*24*3600_000;
 const kept=(await acquire(root,"h95",{...options,now:()=>clock}))!;expect(kept.pending).toBe(1);
 event(options.store,Date.now(),"🧰️framework/a/never.ts","delete");
 const superseded=(await acquire(root,"h95",{...options,now:()=>clock}))!;expect(superseded.pending).toBe(0);
}));

test("a peer's journal event that runs far ahead of the replicated content (47 minutes in the field) still brings the directory into the base and a held lane when the files finally arrive without any new event",scratch(async directory=>{
 const root=live(directory),options=ports(directory);let clock=Date.now();
 event(options.store,1,"seed.rs");await acquire(root,"h95",{...options,now:()=>clock});
 const fresh=["🧰️framework/📥️inputs/📦️metadata/🟨️.mjs","🧰️framework/📥️inputs/📦️metadata/🧪️tests/🟦️.test.ts","🧰️framework/📥️inputs/📦️metadata/🧬️schema/🔣️.json"];
 for(const path of fresh)event(options.store,Date.now(),path,"put",createHash("sha256").update("export const m=1;\n").digest("hex"));
 const early=(await acquire(root,"h95",{...options,now:()=>clock}))!;
 expect(early.pending).toBe(fresh.length);
 for(const minute of [3,10,25,47]){
  clock+=minute*60_000;
  const held=(await acquire(root,"h96",{...options,now:()=>clock}))!;
  if(held.via==="journal")expect(held.pending).toBe(fresh.length);
  for(const path of fresh)expect(existsSync(join(held.snapshotRoot,path))).toBe(false);
 }
 for(const path of fresh)write(root,path,"export const m=1;\n");
 const arrived=(await acquire(root,"h95",{...options,now:()=>clock}))!;
 expect(arrived.pending).toBe(0);
 for(const path of fresh)expect(read(arrived.snapshotRoot,path),path).toBe("export const m=1;\n");
 expect(arrived.digest).toBe(oracle(root,[...all,...fresh]));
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

test("a journal that stopped publishing never freezes the snapshot: a live edit without any event is seen at once by the witness scan and again by the full verification",scratch(async directory=>{
 const root=live(directory),options=ports(directory),start=Date.now(),interval=policy.incremental.fullVerifySeconds*1000;
 event(options.store,1,"seed.rs");
 await acquire(root,"h95",{...options,now:()=>start});
 write(root,"🧰️framework/a/x.ts","export const x=7;\n");
 const early=(await acquire(root,"h95",{...options,now:()=>start+interval-1000}))!;
 expect([early.via,early.witnessed,read(early.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["journal",true,"export const x=7;\n"]);
 const late=(await acquire(root,"h95",{...options,now:()=>start+interval+1000}))!;
 expect([late.via,late.witnessed,read(late.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["listing",true,"export const x=7;\n"]);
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

const walk=(directory:string,at:string=""):Record<string,string>=>{
 const found:Record<string,string>={};
 for(const entry of readdirSync(join(directory,at),{withFileTypes:true})){
  const path=at===""?entry.name:at+"/"+entry.name;
  if(entry.isDirectory())Object.assign(found,walk(directory,path));
  else found[path]=createHash("sha256").update(readFileSync(join(directory,path))).digest("hex");
 }
 return Object.fromEntries(Object.entries(found).sort(([left],[right])=>Buffer.compare(Buffer.from(left),Buffer.from(right))));
};
const applyStep=(root:string,store:string,step:{put:Record<string,string|undefined>;delete:string[]})=>{
 for(const[path,text]of Object.entries(step.put)){
  if(typeof text!=="string")throw Error("Expected fixture content for "+path);
  write(root,path,text);event(store,Date.now(),path);
 }
 for(const path of step.delete){rmSync(join(root,path),{force:true});event(store,Date.now(),path,"delete","0".repeat(64));}
};

test("a lane that replays the generation log equals a whole clone byte for byte and never clones whole after its first acquire (language-agnostic vectors, independent Python hashes)",scratch(async directory=>{
 const root=live(directory),options=ports(directory),clones:string[]=[],watched={...options,cloning:(_lane:string,_files:number,reason:string)=>{clones.push(reason);}};
 for(const[path,text]of Object.entries(deltaLane.initial))write(root,path,text);
 event(options.store,1,"seed.rs");
 const warm=(await acquire(root,"warm",watched))!;
 expect(clones).toEqual(["pin-invalid"]);clones.length=0;
 for(const step of deltaLane.steps){
  applyStep(root,options.store,step);
  const next=(await acquire(root,"warm",watched))!;
  expect(next.consistent).toBe(true);
 }
 expect(clones).toEqual([]);
 const cold=(await acquire(root,"cold",watched))!;
 expect(clones).toEqual(["pin-invalid"]);
 expect(walk(warm.snapshotRoot)).toEqual(deltaLane.expected);
 expect(walk(cold.snapshotRoot)).toEqual(deltaLane.expected);
 expect(walk(warm.snapshotRoot)).toEqual(walk(cold.snapshotRoot));
 expect(snapshotCutV1(options.base!,"warm").hashes.size).toBe(Object.keys(deltaLane.expected).length);
}));

test("a log row with a path that is not a clean relative one (parent step, backslash, drive, absolute) is never replayed: the lane is reconciled by manifest difference and still equals the base",scratch(async directory=>{
 for(const[index,hostile]of["..\\x.ts","../x.ts","C:\\x.ts","/abs/x.ts","🧰️framework\\a\\x.ts","🧰️framework//a/x.ts"].entries()){
  const folder=join(directory,"h"+index);mkdirSync(join(folder,"store"),{recursive:true});await storeGateV1.settle(join(folder,"store"));
  const root=live(folder),options=ports(folder),reasons:string[]=[],watched={...options,cloning:(_lane:string,_files:number,reason:string)=>{reasons.push(reason);}};
  event(options.store,1,"seed.rs");
  const first=(await acquire(root,"warm",watched))!;reasons.length=0;
  write(root,"🧰️framework/a/x.ts","export const x=5;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");
  await acquire(root,"other",watched);reasons.length=0;
  const paths=snapshotBasePathsV1(options.base!);
  const rows=readFileSync(paths.changelog,"utf8").trim().split("\n").map(line=>JSON.parse(line) as {g:number;paths?:string[]});
  writeFileSync(paths.changelog,rows.map(row=>JSON.stringify(row.g===2?{g:2,paths:[hostile]}:row)).join("\n")+"\n");
  const again=(await acquire(root,"warm",watched))!;
  expect(reasons,hostile).toEqual([]);
  expect(read(again.snapshotRoot,"🧰️framework/a/x.ts"),hostile).toBe("export const x=5;\n");
  expect(walk(again.snapshotRoot),hostile).toEqual(walk(snapshotBasePathsV1(options.base!).directory));
  expect(first.digest).not.toBe(again.digest);
 }
}));

test("a base advance killed at any phase is resumed by the next run without a full log row, a whole clone or a full recapture, and ends byte-identical to a fresh capture (language-agnostic vectors, independent Python hashes)",scratch(async directory=>{
 for(const[index,kill]of crashRecovery.phases.entries()){
  const folder=join(directory,"k"+index);mkdirSync(join(folder,"store"),{recursive:true});await storeGateV1.settle(join(folder,"store"));
  const root=live(folder),options=ports(folder),clones:string[]=[],watched={...options,cloning:(_lane:string,_files:number,reason:string)=>{clones.push(reason);}};
  for(const[path,text]of Object.entries(crashRecovery.initial))write(root,path,text);
  event(options.store,1,"seed.rs");
  await acquire(root,"warm",watched);clones.length=0;
  applyStep(root,options.store,crashRecovery.edit);
  let seen=0;
  const killer={...watched,phase:(name:string)=>{if(name===kill.phase&&++seen===kill.nth)throw Error("killed at "+name);}};
  await expect(acquire(root,"killer",killer),kill.phase+kill.nth).rejects.toThrow("killed at "+kill.phase);
  clones.length=0;
  const recovered=(await acquire(root,"warm",watched))!;
  const rows=readFileSync(snapshotBasePathsV1(options.base!).changelog,"utf8").trim().split("\n").map(line=>JSON.parse(line) as {g:number;full?:true});
  expect(rows.filter(row=>row.g>1&&row.full===true),kill.phase+kill.nth).toEqual([]);
  expect(clones,kill.phase+kill.nth).toEqual([]);
  expect(recovered.consistent).toBe(true);
  const fresh=(await acquire(root,"fresh",ports(folder,{base:join(folder,"fresh-base")})))!;
  expect(walk(recovered.snapshotRoot),kill.phase+kill.nth).toEqual(crashRecovery.expected);
  expect(walk(fresh.snapshotRoot)).toEqual(crashRecovery.expected);
  expect(recovered.digest,kill.phase+kill.nth).toBe(fresh.digest);
  expect(recovered.digest).toBe(oracle(root,Object.keys(crashRecovery.expected)));
  expect(existsSync(snapshotBasePathsV1(options.base!).intent)).toBe(false);
  expect(existsSync(snapshotBasePathsV1(options.base!).backup)).toBe(false);
  const again=(await acquire(root,"warm",watched))!;
  expect([again.via,again.digest]).toEqual(["journal",fresh.digest]);
 }
}));

test("cold and warm snapshot acquisition expose their costly phases",async()=>{
 if(process.env.SEMIO_SNAPSHOT_PROFILE_FIXTURE!=="1"){
  const child=Bun.spawn([process.execPath,"test","--test-name-pattern","^cold and warm snapshot acquisition",import.meta.path],{
   env:{...process.env,SEMIO_SNAPSHOT_PROFILE_FIXTURE:"1",SEMIO_REPO_PROFILE:"json"},stdout:"ignore",stderr:"pipe"});
  const [stderr,code]=await Promise.all([new Response(child.stderr).text(),child.exited]);
  expect(code,stderr).toBe(0);
  return;
 }
 await scratch(async directory=>{
  const root=live(directory),options=ports(directory);event(options.store,1,"seed.rs");
  for(const counts of Object.values(captureProfile)){
   const profile=repoProfileV1(),start=profile.summary().rows.length;
   const receipt=await acquire(root,"profile",options);
   expect(receipt?.digest).toBe(oracle(root,all));
   const observed=profile.summary().rows.slice(start).map((row:{phase:string})=>row.phase);
   for(const [phase,count] of Object.entries(counts))expect(observed.filter((name:string)=>name===phase).length,phase).toBe(count);
  }
 })();
});

test("a verified lane checks a rotating bounded window and one full pass after its verification age",scratch(async directory=>{
 const root=live(directory),options=ports(directory),limits={...policy,incremental:{...policy.incremental,materializationBudget:1}};
 let now=1_000_000;
 const run=()=>snapshotAcquireV1({root,lane:"window",mode:"root",base:options.base!,build:true},{...options,now:()=>now},limits)
 event(options.store,1,"seed.rs");
 const first=(await run())!,lost=all.slice(1);
 const missing=()=>lost.filter(file=>!existsSync(join(first.snapshotRoot,file))).length;
 for(const file of lost)rmSync(join(first.snapshotRoot,file));
 expect(missing()).toBe(lost.length);
 await run();
 expect(missing()).toBeGreaterThanOrEqual(lost.length-2);
 expect(missing()).toBeLessThan(lost.length);
 let passes=1;
 while(missing()>0&&passes<all.length+2){await run();passes++;}
 expect(missing()).toBe(0);
 expect(passes).toBeLessThanOrEqual(all.length+1);
 for(const file of lost)rmSync(join(first.snapshotRoot,file));
 now+=policy.incremental.fullVerifySeconds*1000+1;
 const repaired=(await run())!;
 expect(missing()).toBe(0);
 expect(repaired.digest).toBe(first.digest);
 expect(repaired.digest).toBe(oracle(repaired.snapshotRoot,all));
}));

test("a directory that appears in the live tree reaches the next snapshot whether the journal names its files or only the directory, in the base and in a warm lane",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 const first=(await acquire(root,"h95",options))!;
 expect(first.digest).toBe(oracle(root,all));
 const fresh=["🧰️framework/⚛️replace/🟦️.ts","🧰️framework/⚛️replace/🧪️tests/🟦️.ts","🧰️framework/⚛️replace/🔣️.json"];
 for(const path of fresh)write(root,path,"export const r=1;\n");
 event(options.store,Date.now(),"🧰️framework/⚛️replace");
 const bare=(await acquire(root,"h95",options))!;
 for(const path of fresh)expect(read(bare.snapshotRoot,path),path).toBe("export const r=1;\n");
 expect(bare.digest).toBe(oracle(root,[...all,...fresh]));
 write(root,"🧰️framework/b/deep/n.ts","export const n=1;\n");write(root,"🧰️framework/b/deep/target/skip.rs","junk");write(root,"🧰️framework/b/node_modules/dep.js","dep");
 event(options.store,Date.now(),"🧰️framework/b");
 const nested=(await acquire(root,"h95",options))!;
 expect(read(nested.snapshotRoot,"🧰️framework/b/deep/n.ts")).toBe("export const n=1;\n");
 expect(existsSync(join(nested.snapshotRoot,"🧰️framework/b/deep/target"))).toBe(false);
 expect(existsSync(join(nested.snapshotRoot,"🧰️framework/b/node_modules"))).toBe(false);
 expect(nested.digest).toBe(oracle(root,[...all,...fresh,"🧰️framework/b/deep/n.ts"]));
 write(root,"🧰️framework/c/m.ts","export const m=1;\n");event(options.store,Date.now(),"🧰️framework/c/m.ts");
 const files=(await acquire(root,"h95",options))!;
 expect(read(files.snapshotRoot,"🧰️framework/c/m.ts")).toBe("export const m=1;\n");
}));

test("a file that changes on every read ends the advance after the declared rounds at its latest complete version, recorded and retried by the next advance, never a refusal",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 await acquire(root,"h95",options);
 let counter=0,copies=0;
 write(root,"🧰️framework/a/x.ts","export const x=100;\n");event(options.store,Date.now(),"🧰️framework/a/x.ts");
 const churned=(await acquire(root,"h95",{...options,afterCopy:path=>{if(path==="🧰️framework/a/x.ts"){copies++;write(root,path,`export const x=${1000+ ++counter};\n`);}}}))!;
 expect(copies).toBe(policy.incremental.maximumRounds*policy.capture.fileRetries);
 expect(churned.consistent).toBe(false);
 expect(churned.moved).toEqual(["🧰️framework/a/x.ts"]);
 expect(read(churned.snapshotRoot,"🧰️framework/a/x.ts")).toMatch(/^export const x=1\d{3};\n$/u);
 const state=JSON.parse(readFileSync(snapshotBasePathsV1(options.base!).state,"utf8")) as {pending?:Record<string,{operation:string}>};
 expect(state.pending?.["🧰️framework/a/x.ts"]?.operation).toBe("retry");
 const settled=(await acquire(root,"h95",options))!;
 expect(settled.consistent).toBe(true);
 expect(read(settled.snapshotRoot,"🧰️framework/a/x.ts")).toBe(read(root,"🧰️framework/a/x.ts"));
 expect(settled.digest).toBe(oracle(root,all));
 expect(JSON.parse(readFileSync(snapshotBasePathsV1(options.base!).state,"utf8")).pending).toBeUndefined();
}));

test("a command queued behind another advance reports the typed base-queue reason with its position and seconds, and ends after the declared wait",scratch(async directory=>{
 const options=ports(directory),waits:{reason:string;seconds:number;count:number}[]=[];
 let clock=0;
 await snapshotWithBaseLockV1(options.base!,async()=>{
  await expect(snapshotWithBaseLockV1(options.base!,async()=>{},{now:()=>clock,sleep:async()=>{clock+=1000;},wait:wait=>{waits.push(wait);}})).rejects.toThrow("snapshot-base-lock-busy");
 });
 expect(waits.length).toBeGreaterThan(0);
 expect(waits[0]).toEqual({reason:"base-queue",seconds:policy.capture.waitReportSeconds,count:1});
 expect(waits.length).toBe(Math.floor(policy.incremental.lockWaitSeconds/policy.capture.waitReportSeconds));
}));

test("lanes copy from the persistent snapshot in parallel: two commands refreshing their own lane do not wait for each other",scratch(async directory=>{
 const root=live(directory),options=ports(directory,{sleep:milliseconds=>new Promise(done=>setTimeout(done,milliseconds))}),limit=30_000,entered=new Set<string>();
 await acquire(root,"h95",options);
 const {snapshotCloneTreeV1}=await import("../../🪟️copy/🟦️.ts");
 let open=():void=>undefined;const both=new Promise<void>(done=>{open=done;});
 const meeting=(lane:string)=>({...options,clone:async(source:string,target:string,signal?:AbortSignal)=>{
  if(entered.add(lane).size===2)open();
  let timer:ReturnType<typeof setTimeout>|undefined;
  try{await Promise.race([both,new Promise<never>((_,fail)=>{timer=setTimeout(()=>fail(Error("lane "+lane+" copies while the other one waits for it")),limit);})]);}finally{clearTimeout(timer);}
  await snapshotCloneTreeV1(source,target,signal);
 }});
 const [one,two]=await Promise.all([acquire(root,"par-1",meeting("par-1")),acquire(root,"par-2",meeting("par-2"))]);
 expect([...entered].sort()).toEqual(["par-1","par-2"]);
 expect(one!.digest).toBe(two!.digest);expect(one!.digest).toBe(oracle(root,all));
 expect(snapshotBaseReadersV1(options.base!,Date.now())).toBe(0);
}));

test("an advance waits for the commands still copying their lane, names the typed base-readers reason, and a dead reader's registration is void",scratch(async directory=>{
 const options=ports(directory),waits:{reason:string;seconds:number;count:number}[]=[];
 const leave=snapshotBaseReaderEnterV1(options.base!);
 expect(snapshotBaseReadersV1(options.base!,Date.now())).toBe(1);
 let clock=0,ran=false;
 await snapshotBaseReadersDrainV1(options.base!,{now:()=>clock,sleep:async()=>{clock+=1000;if(clock===7000)leave();},wait:wait=>{waits.push(wait);}});ran=true;
 expect(ran).toBe(true);
 expect(waits).toEqual([{reason:"base-readers",seconds:policy.capture.waitReportSeconds,count:1}]);
 const again=snapshotBaseReaderEnterV1(options.base!);
 expect(snapshotBaseReadersV1(options.base!,Date.now(),policy as never,()=>false)).toBe(0);
 again();
 const stuck=snapshotBaseReaderEnterV1(options.base!);clock=0;
 await expect(snapshotBaseReadersDrainV1(options.base!,{now:()=>clock,sleep:async()=>{clock+=1000;}})).rejects.toThrow("snapshot-base-lock-busy");
 stuck();
}));

test("an edit the replica journal never named is still copied, and a journal that stalls cannot make the snapshot declare a stale cut consistent, equal to an independent SHA-256 oracle",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 event(options.store,1,"seed.rs");
 await snapshotAdvanceV1({root,base:options.base!},options);
 write(root,"🧰️framework/a/x.ts","export const x=123456;\n");
 write(root,"🧰️framework/a/z.ts","export const z=3;\n");
 rmSync(join(root,"🧰️framework/a/y.ts"));
 const step=await snapshotAdvanceV1({root,base:options.base!},options);
 expect([step.via,step.witnessed,step.missed,step.changed,step.consistent]).toEqual(["journal",true,3,3,true]);
 const paths=[...all.filter(path=>path!=="🧰️framework/a/y.ts"),"🧰️framework/a/z.ts"];
 expect(read(join(options.base!,"main"),"🧰️framework/a/x.ts")).toBe("export const x=123456;\n");
 expect(step.digest).toBe(oracle(root,paths));
 const idle=await snapshotAdvanceV1({root,base:options.base!},options);
 expect([idle.changed,idle.missed,idle.digest]).toEqual([0,0,step.digest]);
}));
