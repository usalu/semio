import {afterAll,expect,spyOn,test} from "bun:test";
import * as freeSpace from "../../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {createHash} from "node:crypto";
import {chmodSync,cpSync,existsSync,linkSync,utimesSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import * as fsPromises from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {dirname,join} from "node:path";
import {gzipSync} from "node:zlib";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readNativeStorageFundedArtifactUsageV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/💰️funding/📏️usage/🟦️.ts";
import {measureNativeDirectoryUsageV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📏️usage/🟦️.ts";
import {startRemoteCacheServerV1} from "../../../../../🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {FLEET_FETCH_POLICY_V1,fleetFetchContextV1} from "../../🟦️.ts";
import {signFleetDocumentV1,syncFleetIdentityV1} from "../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {blobPathOf,fleetInstallIndexV1,fleetInstallSeedV1,fleetInstallFingerprintV1,fleetInstallLinkBindingV1,fleetInstallLinkTextV1,pruneFleetInstallsV1,fleetInstallAcquireV1,fleetInstallKeyV1,fleetInstallManifestV1,fleetInstallPublishV1,fleetInstallRestoreV1,fleetInstallScopeV1,fleetInstallHostV1,fleetInstallRuntimeV1,type FleetInstallRuntimeV1,type FleetInstallEventV1,type FleetInstallRequestV1,type FleetInstallShapeV1} from "../🟦️.ts";
import installSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import hardlinkCorpus from "./🔗️.json" with {type:"json"};
import metadataCorpus from "./📋️metadata.json" with {type:"json"};
import relocationCorpus from "./🪢️relocation.json" with {type:"json"};
import roomVectors from "./publish-room-vectors.json" with {type:"json"};
import claimVectors from "./claim-loop-vectors.json" with {type:"json"};
import junctionCorpus from "./junction-targets.json" with {type:"json"};
import {captureFleetInstallHardlinksV1} from "../🔗️hardlinks/🟦️.ts";

test("authenticated index inode lower bound follows independent SQLite vectors",()=>{
 const {fleetInstallInodeLowerBoundV1,fleetInstallInodeRefusalV1}=require("../📏️inode/🟦️.ts") as typeof import("../📏️inode/🟦️.ts"),rows=JSON.parse(readFileSync(join(import.meta.dir,"inode-vectors.json"),"utf8")) as {id:string;directories:string[];links:string[];free:number|null;windows:boolean;required:number;refused:boolean}[],db=new Database(":memory:");
 db.run("create table paths(path text not null)");
 for(const row of rows){db.run("delete from paths");for(const path of [...row.directories,...row.links])db.run("insert into paths values (?)",[path]);const countOracle=(db.query(row.windows?"select count(distinct lower(path)) as count from paths":"select count(distinct path) as count from paths").get() as {count:number}).count,oracle=(db.query("select ? < ? as refused").get(row.free,row.required) as {refused:number|null}).refused===1;expect(countOracle,row.id).toBe(row.required);expect(oracle,row.id).toBe(row.refused);const count=fleetInstallInodeLowerBoundV1(row.directories,row.links,row.windows);expect(count,row.id).toBe(row.required);expect(fleetInstallInodeRefusalV1(row.free,count),row.id).toBe(row.refused);}
 db.close();
});

test("planned extraction inode bound includes implied parents and matches SQLite",()=>{
 const {fleetInstallPlannedInodeUpperBoundV1,fleetInstallInodeRefusalV1}=require("../📏️inode/🟦️.ts") as typeof import("../📏️inode/🟦️.ts"),rows=JSON.parse(readFileSync(join(import.meta.dir,"inode-plan-vectors.json"),"utf8")) as {paths:string[];bound:number;free:number|null;refused:boolean}[],db=new Database(":memory:");
 const query=db.query("WITH RECURSIVE paths(path,rest) AS (SELECT '',value FROM json_each(?) UNION ALL SELECT CASE WHEN path='' THEN substr(rest,1,CASE WHEN instr(rest,'/')=0 THEN length(rest) ELSE instr(rest,'/')-1 END) ELSE path||'/'||substr(rest,1,CASE WHEN instr(rest,'/')=0 THEN length(rest) ELSE instr(rest,'/')-1 END) END, CASE WHEN instr(rest,'/')=0 THEN '' ELSE substr(rest,instr(rest,'/')+1) END FROM paths WHERE rest<>'') SELECT count(DISTINCT path) AS count FROM paths WHERE path<>''");
 for(const row of rows){const bound=fleetInstallPlannedInodeUpperBoundV1(row.paths);expect((query.get(JSON.stringify(row.paths)) as {count:number}).count).toBe(row.bound);expect(bound).toBe(row.bound);expect(fleetInstallInodeRefusalV1(row.free,bound+FLEET_FETCH_POLICY_V1.installInodeReserve)).toBe(row.refused);}
 db.close();
});

const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`fleet-install-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ample=async()=>({known:true as const,availableBytes:2**50,totalBytes:undefined,freeInodes:null,source:"reader" as const});
const roots=["node_modules","w/0/node_modules","w/1/node_modules"];
const runtime={bun:"1.4.2",platform:"darwin" as const,arch:"arm64",recipeSha256:"a".repeat(64)};
const projection="b".repeat(64);

const populate=(generation:string,packages:number=60)=>{
 for(const root of roots)mkdirSync(join(generation,...root.split("/")),{recursive:true});
 for(let index=0;index<packages;index++){const folder=join(generation,"node_modules",`pkg-${index}`);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"index.js"),`module.exports=${index};\n`.repeat(40+index));writeFileSync(join(folder,"package.json"),JSON.stringify({name:`pkg-${index}`,version:"1.0.0"}));}
 mkdirSync(join(generation,"node_modules",".bin"),{recursive:true});symlinkSync("../pkg-3/index.js",join(generation,"node_modules",".bin","pkg-3"));
 writeFileSync(join(generation,"w","0","node_modules","w0.txt"),"w0");writeFileSync(join(generation,"w","1","node_modules","w1.txt"),"w1");
 settle(generation);
};
const settle=(generation:string)=>{
 const walk=(path:string)=>{for(const name of readdirSync(path)){const child=join(path,name),facts=lstatSync(child);if(facts.isDirectory()){walk(child);}else if(!facts.isSymbolicLink())utimesSync(child,1_700_000_000,1_700_000_000);}};
 for(const root of roots)walk(join(generation,...root.split("/")));
};
const blobsOf=(store:string):string[]=>{const base=join(store,"v1","fleet","install","blobs"),names:string[]=[];if(existsSync(base))for(const folder of readdirSync(base))if(!folder.startsWith("."))names.push(...readdirSync(join(base,folder)));return names.sort();};

const scanOf=(generation:string)=>async():Promise<FleetInstallShapeV1>=>{
 const rows:string[]=[];let directories=0,files=0,links=0;
 const walk=(path:string,relative:string)=>{for(const name of readdirSync(path).sort()){const child=join(path,name),facts=lstatSync(child),here=`${relative}/${name}`;if(facts.isSymbolicLink()){links++;rows.push(`l ${here} ${readlinkSync(child)}`);}else if(facts.isDirectory()){directories++;rows.push(`d ${here}`);walk(child,here);}else{files++;rows.push(`f ${here} ${createHash("sha256").update(readFileSync(child)).digest("hex")}`);}}};
 for(const root of roots){const path=join(generation,...root.split("/"));if(existsSync(path)){rows.push(`r ${root}`);directories++;walk(path,root);}}
 return {entries:rows.length,directories,files,links,sha256:createHash("sha256").update(rows.join("\n")).digest("hex"),version:1,maximumPathUnits:7} as FleetInstallShapeV1;
};

const template=directory("identity");mkdirSync(join(template,".cache","f"),{recursive:true});writeFileSync(join(template,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:template,key:"k"}));
await syncFleetIdentityV1({root:template});
const LOCK='{"lockfileVersion":1,"packages":{"left":["left@1.0.0","",{},"sha512-AAAA"],"right":["right@2.0.0","",{},"sha512-BBBB"],"app":["app@workspace:."]}}';
const join_=(generation:string,store:string)=>{
 mkdirSync(join(generation,".cache","f"),{recursive:true});cpSync(join(template,".cache","f","identity"),join(generation,".cache","f","identity"),{recursive:true});
 writeFileSync(join(generation,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"k"}));
 try{mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});}catch{return;}cpSync(join(template,".cache","f","identity","registration.json"),join(store,"v1","origins","g1-m01","fleet-auth.json"));
 if(!existsSync(join(generation,"bun.lock")))writeFileSync(join(generation,"bun.lock"),LOCK);
};
const request=(generation:string,store:string,remote?:{endpoint:string;instance:string;token:string|undefined;authenticated:boolean}):FleetInstallRequestV1=>(join_(generation,store),{
 context:fleetFetchContextV1({},generation,{storeRoot:store,freeSpace:ample,remote}),projectionSha256:projection,runtime,directory:generation,lockFile:"bun.lock",storeRoot:"/stores/default",roots,check:()=>{},scan:scanOf(generation),
 remove:async path=>{rmSync(path,{recursive:true,force:true});},installed:()=>"c".repeat(64),
});

const python=async(program:string,input:string)=>{const child=Bun.spawn(["python3","-I","-c",program,input],{stdout:"pipe",stderr:"pipe"}),[out,code]=await Promise.all([new Response(child.stdout).text(),child.exited]);expect(code).toBe(0);return out.trim().split("\n");};

test("authenticated index inode refusal propagates without local installation",async()=>{
 const store=directory("inode-store"),source=directory("inode-source"),target=directory("inode-target");populate(source);expect(await fleetInstallPublishV1(request(source,store))).toBe(true);let installed=0,qualified=0;
 const observed:string[]=[];const mock=spyOn(freeSpace,"readFreeSpaceV1").mockImplementation((path)=>{observed.push(path);return {known:true,availableBytes:1000000,totalBytes:2000000,freeInodes:0,totalInodes:100,source:"reader"};});
 try{await expect(fleetInstallScopeV1(request(target,store),{install:async()=>{installed++;},qualify:async()=>{qualified++;}})).rejects.toMatchObject({code:"FLEET_INSTALL_INODES_INSUFFICIENT",path:target,available:0});expect(installed).toBe(0);expect(qualified).toBe(0);expect(observed).toEqual([target]);expect(existsSync(join(target,"node_modules"))).toBe(false);}finally{mock.mockRestore();}
});

test("signed planned entry budget refuses before extraction without falling back locally",async()=>{
 const store=directory("inode-budget-store"),source=directory("inode-budget-source"),target=directory("inode-budget-target");populate(source,4);expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 const folder=join(store,"v1","fleet","install"),manifest=JSON.parse(readFileSync(join(folder,fleetInstallKeyV1(projection,runtime)+".json"),"utf8")),index=await fleetInstallIndexV1(folder,manifest);expect(index).toBeDefined();expect(index!.units.length).toBe(6);expect(index!.links.some(link=>link.path==="node_modules/.bin/pkg-3"&&link.target==="../pkg-3/index.js")).toBe(true);
 const required=Math.max(index!.inodeUpperBound,manifest.shape.entries)+FLEET_FETCH_POLICY_V1.installInodeReserve,available=required-1;let installed=0,qualified=0;writeFileSync(join(target,"current-generation"),"preserved");
 const mock=spyOn(freeSpace,"readFreeSpaceV1").mockImplementation(()=>({known:true,availableBytes:1000000,totalBytes:2000000,freeInodes:available,totalInodes:1000000,source:"reader"}));
 try{await expect(fleetInstallScopeV1(request(target,store),{install:async()=>{installed++;},qualify:async()=>{qualified++;}})).rejects.toMatchObject({code:"FLEET_INSTALL_INODES_INSUFFICIENT",available,required});expect(installed).toBe(0);expect(qualified).toBe(0);expect(existsSync(join(target,"node_modules"))).toBe(false);expect(readFileSync(join(target,"current-generation"),"utf8")).toBe("preserved");}
 finally{mock.mockRestore();}
});

test("an authenticated inconsistent inode bound refuses local fallback",async()=>{
 const store=directory("inode-forge-store"),source=directory("inode-forge-source"),target=directory("inode-forge-target");populate(source);expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 const folder=join(store,"v1","fleet","install"),file=join(folder,fleetInstallKeyV1(projection,runtime)+".json"),manifest=JSON.parse(readFileSync(file,"utf8")),index=await fleetInstallIndexV1(folder,manifest);expect(index).toBeDefined();
 const bytes=gzipSync(Buffer.from(JSON.stringify({...index,inodeUpperBound:0}))),digest=createHash("sha256").update(bytes).digest("hex"),blob=blobPathOf(folder,digest);mkdirSync(dirname(blob),{recursive:true});writeFileSync(blob,bytes);manifest.index={...manifest.index,sha256:digest,bytes:bytes.length};
 const origin=manifest.publisher.origin,text=JSON.stringify([installSchema.definitions.InstallIndex.properties.version.const,origin,manifest.key,digest,manifest.fingerprint,installSchema.definitions.InstallShapeSignedFields.const.map(field=>manifest.shape[field]),manifest.lock.sha256,manifest.projectionSha256,manifest.installed,manifest.roots,manifest.storeRoot]);
 const signature=signFleetDocumentV1(source,"cache-write","install-pack",text)!;manifest.publisher={origin:signature.origin,signature:signature.signature};writeFileSync(file,JSON.stringify(manifest));let installed=0;
 await expect(fleetInstallScopeV1(request(target,store),{install:async()=>{installed++;},qualify:async()=>{}})).rejects.toMatchObject({code:"FLEET_INSTALL_INODE_PROOF_INVALID"});expect(installed).toBe(0);expect(existsSync(join(target,"node_modules"))).toBe(false);
},30000);

test("an unavailable inode count preserves supported restore behavior",async()=>{
 const store=directory("inode-unknown-store"),source=directory("inode-unknown-source"),target=directory("inode-unknown-target");populate(source);expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 const mock=spyOn(freeSpace,"readFreeSpaceV1").mockImplementation(()=>({known:true,availableBytes:1000000,totalBytes:2000000,freeInodes:null,source:"reader"}));
 try{expect(await fleetInstallRestoreV1(request(target,store))).toBe(true);expect(existsSync(join(target,"node_modules","pkg-0","index.js"))).toBe(true);}
 finally{mock.mockRestore();}
},30000);

test("the signed shape contract has its own cache key and does not reuse an old signed pack",async()=>{
 const store=directory("old-shape-store"),source=directory("old-shape-source");populate(source);const input=request(source,store),key=fleetInstallKeyV1(projection,runtime);
 const oldKey="inst-"+createHash("sha256").update(JSON.stringify([2,projection,runtime.bun,runtime.platform,runtime.arch,runtime.recipeSha256])).digest("hex");
 expect(installSchema.definitions.InstallIndex.properties.version.const).toBe(3);expect(key).not.toBe(oldKey);
 const folder=join(store,"v1","fleet","install"),freshPath=join(folder,key+".json"),oldPath=join(folder,oldKey+".json");
 expect(await fleetInstallPublishV1(input)).toBe(true);const old=JSON.parse(readFileSync(freshPath,"utf8"));old.key=oldKey;const origin=old.publisher.origin;
 const oldText=JSON.stringify([2,origin,old.key,old.index.sha256,old.fingerprint,old.shape.sha256,old.lock.sha256,old.projectionSha256,old.installed,old.roots,old.storeRoot]);
 const signed=signFleetDocumentV1(source,"cache-write","install-pack",oldText)!;old.publisher={origin:signed.origin,signature:signed.signature};const oldBytes=JSON.stringify(old);writeFileSync(oldPath,oldBytes);rmSync(freshPath);
 expect(await fleetInstallPublishV1(input)).toBe(true);expect(existsSync(freshPath)).toBe(true);expect(readFileSync(oldPath,"utf8")).toBe(oldBytes);
});

test("the signed install shape rejects count tampering before restore",async()=>{
 const fixture=JSON.parse(readFileSync(join(import.meta.dir,"shape-signature.json"),"utf8")) as {signedFields:string[];numericFields:string[]};
 expect(installSchema.definitions.InstallShapeSignedFields.const).toEqual(fixture.signedFields);
 const store=directory("shape-signed-store"),source=directory("shape-signed-source");populate(source);expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 const manifestPath=join(store,"v1","fleet","install",fleetInstallKeyV1(projection,runtime)+".json"),manifest=JSON.parse(readFileSync(manifestPath,"utf8"));
 for(const field of fixture.numericFields){const target=directory("shape-tamper"),events:string[]=[],edited=structuredClone(manifest);edited.shape[field]++;const input={...request(target,store),event:(row:{stage:string;detail:string})=>events.push(row.stage+":"+row.detail)};
  expect(await fleetInstallRestoreV1(input,edited),field).toBe(false);expect(events.some(row=>row.startsWith("restore:")),field).toBe(false);expect(existsSync(join(target,"node_modules")),field).toBe(false);
 }
});

test("a published install tree is restored on another machine with the same shape; python's tarfile lists the same members",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);
 const key=fleetInstallKeyV1(projection,runtime),context=request(one,store).context,manifest=await fleetInstallManifestV1(context,key);
 expect(manifest?.index.packedBytes).toBeGreaterThan(1000);expect(manifest?.shape.links).toBe(1);
 const index=await fleetInstallIndexV1(join(store,"v1","fleet","install"),manifest!);expect(index?.units.length).toBe(62);
 const members:string[]=[];
 for(const unit of index!.units)members.push(...await python("import sys,tarfile\nprint('\\n'.join(m.name.rstrip('/') for m in tarfile.open(sys.argv[1],'r:gz').getmembers() if m.isfile() or m.issym()))",join(store,"v1","fleet","install","blobs",unit.sha256.slice(0,2),unit.sha256)));
 members.push(...index!.links.map(link=>link.path));
 const paths=[...members,...index!.directories,...index!.hardlinks.map(link=>link.path)];
 const oracle=await python("import json,sys\npaths=json.loads(sys.argv[1]); seen=set()\nfor path in paths:\n parts=path.split('/')\n for end in range(1,len(parts)+1): seen.add('/'.join(parts[:end]))\nprint(len(seen))",JSON.stringify(paths));
 expect(index!.inodeUpperBound).toBeGreaterThanOrEqual(Number(oracle[0]));
 const expected:string[]=[];const collect=(path:string,relative:string)=>{for(const name of readdirSync(path)){const child=join(path,name),facts=lstatSync(child);if(facts.isDirectory())collect(child,`${relative}/${name}`);else expected.push(`${relative}/${name}`);}};
 for(const root of roots)collect(join(one,...root.split("/")),root);
 expect(members.filter(Boolean).sort()).toEqual(expected.sort());
 expect(await fleetInstallRestoreV1(request(two,store))).toBe(true);
 expect(await scanOf(two)()).toEqual(await scanOf(one)());
 expect(readlinkSync(join(two,"node_modules",".bin","pkg-3"))).toBe("../pkg-3/index.js");
 expect(readFileSync(join(two,"node_modules","pkg-7","index.js"),"utf8")).toBe(readFileSync(join(one,"node_modules","pkg-7","index.js"),"utf8"));
});

test("generations that share packages share blobs: the second pack stores only what differs, and the same tree packs to the same blobs from another path",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two"),three=directory("three");populate(one);
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);const before=blobsOf(store);
 cpSync(one,two,{recursive:true,verbatimSymlinks:true});rmSync(join(two,".cache"),{recursive:true,force:true});settle(two);
 writeFileSync(join(two,"node_modules","pkg-9","index.js"),"changed\n");settle(two);
 const events:string[]=[];
 expect(await fleetInstallPublishV1({...request(two,store),projectionSha256:"d".repeat(64),event:event=>events.push(event.stage)})).toBe(true);
 const after=blobsOf(store);expect(after.length-before.length,"one changed package and one new index").toBe(2);expect(before.every(name=>after.includes(name))).toBe(true);
 cpSync(one,three,{recursive:true,verbatimSymlinks:true});rmSync(join(three,".cache"),{recursive:true,force:true});settle(three);
 const other=directory("store-b");expect(await fleetInstallPublishV1(request(three,other))).toBe(true);
 expect(blobsOf(other),"an independent store receives byte-identical blobs").toEqual(before);
});

test("an installed and sealed generation that was never published is seeded into the fleet; seeding twice publishes nothing more",async()=>{
 const store=directory("store"),generations=[directory("s0"),directory("s1"),directory("s2")];
 generations.forEach((generation,index)=>{populate(generation);writeFileSync(join(generation,"node_modules","own.txt"),String(index));settle(generation);});
 const requests=generations.map((generation,index)=>({...request(generation,store),projectionSha256:index.toString(16).padStart(64,"1")}));
 expect(await fleetInstallSeedV1(requests)).toEqual({published:3,present:0,failed:0});
 const blobs=blobsOf(store).length;
 expect(await fleetInstallSeedV1(requests)).toEqual({published:0,present:3,failed:0});expect(blobsOf(store).length).toBe(blobs);
 for(const [index,generation] of generations.entries()){const target=directory("fresh");expect(await fleetInstallRestoreV1({...request(target,store),projectionSha256:index.toString(16).padStart(64,"1")})).toBe(true);expect(readFileSync(join(target,"node_modules","own.txt"),"utf8")).toBe(String(index));expect(await scanOf(target)()).toEqual(await scanOf(generation)());}
});

test("a second publish of the same state is skipped",async()=>{
 const store=directory("store"),one=directory("one");populate(one);const events:string[]=[];
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);
 expect(await fleetInstallPublishV1({...request(one,store),event:event=>events.push(event.stage)})).toBe(true);expect(events).toEqual(["skip"]);
 expect(readdirSync(join(store,"v1","fleet","install")).filter(name=>name.endsWith(".json")).length).toBe(1);
});

test("a tree with an absolute symbolic link is never published",async()=>{
 const store=directory("store"),one=directory("one");populate(one);symlinkSync("/Users/someone/checkout/.cache/b/d",join(one,"node_modules","absolute"));
 expect(await fleetInstallPublishV1(request(one,store))).toBe(false);expect(existsSync(join(store,"v1","fleet","install"))).toBe(false);
});

test("publication rejects a link retargeted by the mandatory installed scan",async()=>{
 const store=directory("store"),one=directory("before-metadata"),endpoint=join(one,"node_modules","changed");
 populate(one);symlinkSync("pkg-3/index.js",endpoint);
 const original=request(one,store),events:string[]=[];
 const result=await fleetInstallPublishV1({...original,scan:async()=>{
  const shape=await original.scan();rmSync(endpoint);symlinkSync("../../external",endpoint);
  return shape;
 },event:event=>events.push(event.detail)});
 expect(result).toBe(false);
 expect(events).toEqual(["non-relocatable link node_modules/changed"]);
 expect(existsSync(join(store,"v1","fleet","install"))).toBe(false);
});

test("a tampered archive is refused and leaves the target without any placed root",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);await fleetInstallPublishV1(request(one,store));
 const folder=join(store,"v1","fleet","install","blobs"),manifest=JSON.parse(readFileSync(join(store,"v1","fleet","install",fleetInstallKeyV1(projection,runtime)+".json"),"utf8")),victim=blobsOf(store).find(name=>name!==manifest.index.sha256)!,file=join(folder,victim.slice(0,2),victim),bytes=readFileSync(file);bytes[bytes.length>>1]^=0xff;writeFileSync(file,bytes);
 expect(await fleetInstallRestoreV1(request(two,store))).toBe(false);
 for(const root of roots)expect(existsSync(join(two,...root.split("/")))).toBe(false);
});

test("a restored tree whose shape differs from the publisher's scan is removed",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);await fleetInstallPublishV1(request(one,store));
 const events:string[]=[],published=await scanOf(one)();const liar={...request(two,store),scan:async()=>({...(await scanOf(two)()),entries:1}),event:(event:FleetInstallEventV1)=>events.push(event.detail)};
 expect(await fleetInstallRestoreV1(liar)).toBe(false);expect(events.some(event=>event.includes(`"field":"entries"`)&&event.includes(`"expected":${published.entries}`)&&event.includes(`"actual":1`))).toBe(true);for(const root of roots)expect(existsSync(join(two,...root.split("/")))).toBe(false);
});

test("two machines that want the same state: one installs under the fleet claim, the other waits and restores; the install runs once",async()=>{
 const server=await startRemoteCacheServerV1({directory:directory("cache"),host:"127.0.0.1",port:0,maximumBytes:2**28,maximumEntryBytes:2**26,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-secret"}});
 try{
  const store=directory("store"),remote={endpoint:server.url,instance:"main",token:"w-secret",authenticated:true},machines=[directory("a"),directory("b")];let installs=0;
  const work=async(generation:string)=>{
   const request_=request(generation,store,remote),acquired=await fleetInstallAcquireV1(request_);
   if(acquired.restored)return "restored";
   installs++;await Bun.sleep(900);populate(generation);const published=await acquired.publish();await acquired.release();expect(published).toBe(true);return "installed";
  };
  const outcomes=await Promise.all(machines.map(work));
  expect(installs).toBe(1);expect(outcomes.sort()).toEqual(["installed","restored"]);
  expect(await scanOf(machines[0]!)()).toEqual(await scanOf(machines[1]!)());
  const third=directory("c");expect((await fleetInstallAcquireV1(request(third,store,remote))).restored).toBe(true);
 }finally{await server.stop();}
},60000);

test("with the cache server unreachable the install still proceeds locally and publishes to the store",async()=>{
 const server=await startRemoteCacheServerV1({directory:directory("cache"),host:"127.0.0.1",port:0,maximumBytes:2**26,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w"}});
 const remote={endpoint:server.url,instance:"main",token:"w",authenticated:true};await server.stop();
 const store=directory("store"),one=directory("one"),started=performance.now(),acquired=await fleetInstallAcquireV1(request(one,store,remote));
 expect(acquired.restored).toBe(false);populate(one);expect(await acquired.publish()).toBe(true);await acquired.release();expect(performance.now()-started).toBeLessThan(30000);
});

test("a machine without a group store gets a no-op acquisition",async()=>{
 const one=directory("one"),acquired=await fleetInstallAcquireV1({...request(one,"/unused"),context:fleetFetchContextV1({SEMIO_FLEET_FETCH:"off"},one)});
 expect(acquired.restored).toBe(false);expect(await acquired.publish()).toBe(false);
});

test("the store keeps only the newest published states and removes the blobs nobody names",async()=>{
 const store=directory("store"),keep=FLEET_FETCH_POLICY_V1.installKeepStates;let clock=Date.now();
 for(let index=0;index<keep+3;index++){
  const generation=directory(`g${index}`);populate(generation);writeFileSync(join(generation,"node_modules","state.txt"),String(index));
  const base=request(generation,store);
  expect(await fleetInstallPublishV1({...base,projectionSha256:index.toString(16).padStart(64,"0"),context:fleetFetchContextV1({},generation,{storeRoot:store,freeSpace:ample,remote:undefined,now:()=>clock+=1000})})).toBe(true);
 }
 const folder=join(store,"v1","fleet","install");
 expect(await pruneFleetInstallsV1(folder,clock),"only the state files of the three dropped states are old enough").toBe(3);
 const names=readdirSync(folder);
 expect(names.filter(name=>name.endsWith(".json")).length).toBe(keep);
 const before=blobsOf(store).length;expect(await pruneFleetInstallsV1(folder,clock)).toBe(0);expect(blobsOf(store).length).toBe(before);
 const removed=await pruneFleetInstallsV1(folder,clock+2*3600000);expect(removed,"the indexes and units of the three dropped states").toBeGreaterThanOrEqual(6);
 const kept=new Set<string>();for(const name of readdirSync(folder).filter(name=>name.endsWith(".json"))){const manifest=JSON.parse(readFileSync(join(folder,name),"utf8")),index=await fleetInstallIndexV1(folder,manifest);kept.add(manifest.index.sha256);for(const unit of index!.units)kept.add(unit.sha256);}
 expect(blobsOf(store).sort()).toEqual([...kept].sort());
});

test("each runtime keeps its own newest states: a machine that publishes often does not push out the state of another platform",async()=>{
 const store=directory("runtimes"),folder=join(store,"v1","fleet","install"),keep=FLEET_FETCH_POLICY_V1.installKeepStates;let clock=Date.now();
 const publish=async(index:number,platform:"darwin"|"linux")=>{
  const generation=directory(`r${index}`);populate(generation,3);writeFileSync(join(generation,"node_modules","state.txt"),String(index));
  const base=request(generation,store);
  expect(await fleetInstallPublishV1({...base,runtime:{...base.runtime,platform},projectionSha256:index.toString(16).padStart(64,"0"),context:fleetFetchContextV1({},generation,{storeRoot:store,freeSpace:ample,remote:undefined,now:()=>++clock})})).toBe(true);
 };
 await publish(0,"linux");
 for(let index=1;index<=keep+2;index++)await publish(index,"darwin");
 await pruneFleetInstallsV1(folder,clock);
 const platforms=readdirSync(folder).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(folder,name),"utf8")).runtime.platform);
 expect(platforms.filter(platform=>platform==="linux").length).toBe(1);
 expect(platforms.filter(platform=>platform==="darwin").length).toBe(keep);
 expect(keep).toBeLessThanOrEqual(4);
});

test("absolute links into the dependency store are published and rewritten to the restoring checkout's store; other absolute links stay refused",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);
 symlinkSync("/stores/default/j/owner20/w/0/node_modules/react",join(one,"node_modules","react"));
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);
 const moved={...request(two,store),storeRoot:"/elsewhere/.cache/b/d/m"};
 expect(await fleetInstallRestoreV1(moved)).toBe(true);
 expect(readlinkSync(join(two,"node_modules","react"))).toBe("/elsewhere/.cache/b/d/m/j/owner20/w/0/node_modules/react");
 expect(readlinkSync(join(two,"node_modules",".bin","pkg-3"))).toBe("../pkg-3/index.js");
 const outside=directory("outside");populate(outside);symlinkSync("/Users/someone/checkout/x",join(outside,"node_modules","x"));
 expect(await fleetInstallPublishV1({...request(outside,directory("store2"))})).toBe(false);
});

test("links to workspace packages and to the store below one worktree root are published and follow the restoring worktree",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);
 symlinkSync("/Users/Shared/semio/🧰️framework/pkg/rust",join(one,"node_modules","semio-pkg"));
 symlinkSync("/Users/Shared/semio/.cache/b/d/m/j/owner20/node_modules/react",join(one,"node_modules","react"));
 const published={...request(one,store),storeRoot:"/Users/Shared/semio"};
 expect(await fleetInstallPublishV1(published)).toBe(true);
 expect(await fleetInstallRestoreV1({...request(two,store),storeRoot:"/Volumes/other/checkout"})).toBe(true);
 expect(readlinkSync(join(two,"node_modules","semio-pkg"))).toBe("/Volumes/other/checkout/🧰️framework/pkg/rust");
 expect(readlinkSync(join(two,"node_modules","react"))).toBe("/Volumes/other/checkout/.cache/b/d/m/j/owner20/node_modules/react");
 const foreign=directory("foreign");populate(foreign);symlinkSync("/Users/ueli/Documents/semio/x",join(foreign,"node_modules","x"));
 expect(await fleetInstallPublishV1({...request(foreign,directory("store3")),storeRoot:"/Users/Shared/semio"})).toBe(false);
});

test("Windows junction targets agree with the independent Windows path oracle",async()=>{
 const [oracle]=await python(`import json,ntpath,re,sys
from pathlib import PureWindowsPath

def classify(row):
 raw=row['raw']
 target=raw[4:] if raw.startswith((chr(92)*2+'?'+chr(92),chr(92)+'??'+chr(92))) else raw
 if PureWindowsPath(target).is_absolute():
  path=PureWindowsPath(target); root=PureWindowsPath(row['root']); base=path.anchor
  if len(base)!=3 or base[1]!=':' or str(path)!=target.replace('/',chr(92)):
   return False
  for part in path.parts[1:]:
   if part in ('.','..') or any(c in part for c in '<>:"|?*') or part.endswith((' ','.')) or PureWindowsPath(part).is_reserved():
    return False
  left=path.parts[1:]; right=root.parts[1:]
  if path.drive.upper()!=root.drive.upper() or left[:len(right)]!=right:
   return False
  tail=left[len(right):]
  return '/'+'/'.join(tail) if tail else ''
 if raw.startswith((chr(92),'/')) or ntpath.splitdrive(raw)[0]:
  return False
 moved=ntpath.normpath(ntpath.join(ntpath.dirname(row['link']),raw)); prefix=chr(92)
 return False if moved=='..' or moved.startswith('..'+prefix) else None
print(json.dumps([classify(row) for row in json.loads(sys.argv[1])]))`,JSON.stringify(junctionCorpus));
 expect(JSON.parse(oracle!)).toEqual(junctionCorpus.map(row=>row.suffix));
 for(const row of junctionCorpus){
  const binding=fleetInstallLinkBindingV1(row.raw,row.link,row.root,"win32");
  expect(binding===undefined?false:binding.kind==="relative"?null:binding.suffix,row.id).toBe(row.suffix);
 }
});

test.skipIf(process.platform==="win32")("POSIX fleet publication refuses a dot escape beginning with the store prefix",async()=>{
 const source=directory("refused-junction"),installed=join(source,"node_modules"),fleet=directory("fleet"),events:string[]=[];
 mkdirSync(installed);symlinkSync("/safe-checkout/../external",join(installed,"outside"),"dir");
 const input={...request(source,fleet),storeRoot:"/safe-checkout",event:(event:{detail:string})=>events.push(event.detail)};
 expect(await fleetInstallPublishV1(input)).toBe(false);
 expect(events).toEqual(["non-relocatable link node_modules/outside"]);
});

test("signed fleet pack relocates a real workspace directory link into the consuming checkout",async()=>{
 const fleet=directory("junction-fleet"),publisher=directory("junction-publisher"),consumer=directory("junction-consumer");
 const source=join(publisher,"g"),target=join(consumer,"g"),link=join("node_modules","workspace");
 for(const [checkout,marker] of [[publisher,"publisher"],[consumer,"consumer"]] as const){
  const provider=join(checkout,"provider");mkdirSync(provider);writeFileSync(join(provider,"owner"),marker);
  mkdirSync(join(checkout,"g"));
 }
 mkdirSync(join(source,"node_modules"));
 symlinkSync(join(publisher,"provider"),join(source,link),process.platform==="win32"?"junction":"dir");
 const platformRuntime={...runtime,platform:process.platform==="win32"?"win32" as const:runtime.platform};
 expect(await fleetInstallPublishV1({...request(source,fleet),runtime:platformRuntime,storeRoot:publisher})).toBe(true);
 expect(await fleetInstallRestoreV1({...request(target,fleet),runtime:platformRuntime,storeRoot:consumer})).toBe(true);
 expect(realpathSync(join(target,link))).toBe(realpathSync(join(consumer,"provider")));
 expect(readFileSync(join(target,link,"owner"),"utf8")).toBe("consumer");
 expect(readFileSync(join(source,link,"owner"),"utf8")).toBe("publisher");
});

test.skipIf(process.platform==="win32")("Windows junction spellings yield the same portable fingerprint across drives",async()=>{
 expect(fleetInstallLinkTextV1("\\\\?\\C:\\s\\j\\x","win32")).toBe("C:/s/j/x");expect(fleetInstallLinkTextV1("C:\\s\\j","linux")).toBe("C:\\s\\j");
 const make=(store:string)=>{const tree=directory("junction");mkdirSync(join(tree,"node_modules"),{recursive:true});symlinkSync(store+"\\j\\owner\\pkg",join(tree,"node_modules","pkg"));symlinkSync("..\\rel",join(tree,"node_modules","rel"));return tree;};
 const left=make("C:\\stores\\a"),right=make("D:\\other"),none=()=>{};
 const a=await fleetInstallFingerprintV1(left,["node_modules"],"C:\\stores\\a",none,"win32"),b=await fleetInstallFingerprintV1(right,["node_modules"],"D:\\other",none,"win32");
 expect(a).toBe(b);

});

for(const {alias,root,preserve} of relocationCorpus)test("fleet relocation preserves another checkout through a "+alias+" alias",async()=>{
 const fleet=directory("fleet"),source=directory("source"),target=directory("target"),mounted=directory("mounted");
 const type=process.platform==="win32"?"junction":"dir",provider=join(source,"packages","workspace");
 const live=join(mounted,...root.slice(alias.length).split("/").filter(Boolean));
 mkdirSync(provider,{recursive:true});mkdirSync(live,{recursive:true});
 const originalRoot=join(source,...root.split("/"));mkdirSync(originalRoot,{recursive:true});
 symlinkSync(provider,join(originalRoot,"workspace"),type);
 expect(await fleetInstallPublishV1({...request(source,fleet),storeRoot:source,roots:[root]})).toBe(true);
 const location=join(target,...alias.split("/")),binding=join(live,"workspace");
 mkdirSync(dirname(location),{recursive:true});
 symlinkSync(provider,binding,type);symlinkSync(mounted,location,type);
 const observe=()=>python("import os,sys; print(os.readlink(sys.argv[1]))",binding);
 const original=readlinkSync(binding),before=await observe();
 expect(await fleetInstallRestoreV1({...request(target,fleet),storeRoot:target,roots:[root]})).toBe(false);
 expect(JSON.stringify(await observe())===JSON.stringify(before)).toBe(preserve);
 expect(readlinkSync(binding)===original).toBe(preserve);
});

test("fleet restore refuses a mounted workspace slot before creating dependency directories",async()=>{
 const store=directory("store"),source=directory("source"),target=directory("target"),mounted=directory("mounted");
 populate(source);
 expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 const restore=request(target,store);
 mkdirSync(join(target,"w"));
 symlinkSync(mounted,join(target,"w","0"),process.platform==="win32"?"junction":"dir");
 expect(await fleetInstallRestoreV1(restore)).toBe(false);
 expect(readdirSync(mounted)).toEqual([]);
 expect(existsSync(join(target,"node_modules"))).toBe(false);
});

test("attack: a pack from another lockfile, an unsigned or re-signed pack and a pack of an unregistered origin are never restored; the right one is",async()=>{
 const store=directory("store"),one=directory("one"),two=directory("two");populate(one);
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);
 const key=fleetInstallKeyV1(projection,runtime),manifestFile=join(store,"v1","fleet","install",key+".json");
 const manifest=JSON.parse(readFileSync(manifestFile,"utf8"));
 expect(manifest.lock.packages,"the two packages with a tarball integrity").toBe(2);expect(manifest.publisher.origin).toBe("g1-m01");
 const other=request(directory("c"),store);writeFileSync(join(other.directory,"bun.lock"),LOCK.replace("sha512-BBBB","sha512-EVIL"));
 expect(await fleetInstallRestoreV1(other),"a lockfile that pins other integrities").toBe(false);
 const rewrite=(change:(value:any)=>void)=>{const value=JSON.parse(readFileSync(manifestFile,"utf8"));change(value);writeFileSync(manifestFile,JSON.stringify(value)+"\n");};
 rewrite(value=>{value.fingerprint="f".repeat(64);});
 expect(await fleetInstallRestoreV1(request(two,store)),"a manifest edited after signing").toBe(false);
 rewrite(value=>{value.fingerprint=manifest.fingerprint;value.lock.sha256="e".repeat(64);});
 expect(await fleetInstallRestoreV1(request(directory("d"),store)),"a lock digest edited to match another lockfile").toBe(false);
 rewrite(value=>{value.lock=manifest.lock;value.publisher.origin="g1-m77";});
 expect(await fleetInstallRestoreV1(request(directory("e"),store)),"signed by an origin the group store does not register").toBe(false);
 rewrite(value=>{value.publisher=manifest.publisher;});
 const good=request(directory("f"),store);expect(await fleetInstallRestoreV1(good),"the original manifest restores").toBe(true);
 const lone=directory("g");populate(lone);
 const stranger=request(lone,store);rmSync(join(lone,".cache","f","identity"),{recursive:true,force:true});
 expect(await fleetInstallPublishV1({...stranger,replace:true} as never,true),"a machine without a fleet identity cannot publish a pack").toBe(false);
});

const manifestCount=(store:string):number=>{const folder=join(store,"v1","fleet","install");return existsSync(folder)?readdirSync(folder).filter(name=>name.endsWith(".json")).length:0;};
const scopeRequest=(generation:string,store:string,scope:number,klass:FleetInstallRuntimeV1,change:number):FleetInstallRequestV1=>{
 const base=request(generation,store);if(change>0)writeFileSync(join(generation,"bun.lock"),LOCK.replace("sha512-BBBB",`sha512-C${change}`));
 return {...base,projectionSha256:createHash("sha256").update(`scope-${scope}-${change}`).digest("hex"),runtime:klass};
};
const fundMachine=async(store:string,klass:FleetInstallRuntimeV1,changes:ReadonlyMap<number,number>=new Map(),breakQualify:ReadonlySet<number>=new Set())=>{
 const outcomes:string[]=[],trees:string[]=[],published:boolean[]=[];let installs=0;
 for(const scope of [0,1,2]){
  const generation=directory(`scope-${scope}`);trees.push(generation);let qualified=0;
  const result=await fleetInstallScopeV1(scopeRequest(generation,store,scope,klass,changes.get(scope)??0),{
   install:async()=>{installs++;populate(generation);writeFileSync(join(generation,"node_modules","scope.txt"),`scope ${scope}`);settle(generation);},
   qualify:async()=>{if(breakQualify.has(scope)&&qualified++===0)throw Error("injected: tree does not qualify");return scanOf(generation)();},
  });
  outcomes.push(result.origin);published.push(result.published);
 }
 return {installs,outcomes,trees,published};
};
const linux=(arch:string):FleetInstallRuntimeV1=>({...runtime,platform:"linux",arch});

test("scope law: an equal second machine of the class performs 0 installs, one changed lock installs 1 scope, another class installs and publishes under its own key",async()=>{
 const store=directory("store"),first=await fundMachine(store,runtime);
 expect(first.outcomes).toEqual(["installed","installed","installed"]);expect(first.installs).toBe(3);expect(first.published).toEqual([true,true,true]);expect(manifestCount(store)).toBe(3);
 const second=await fundMachine(store,runtime);
 expect(second.outcomes).toEqual(["restored","restored","restored"]);expect(second.installs).toBe(0);expect(second.published).toEqual([false,false,false]);expect(manifestCount(store)).toBe(3);
 for(let index=0;index<3;index++){expect(await scanOf(second.trees[index]!)()).toEqual(await scanOf(first.trees[index]!)());expect(readFileSync(join(second.trees[index]!,"node_modules","scope.txt"),"utf8")).toBe(`scope ${index}`);}
 const third=await fundMachine(store,runtime,new Map([[1,1]]));
 expect(third.outcomes).toEqual(["restored","installed","restored"]);expect(third.installs).toBe(1);expect(manifestCount(store)).toBe(4);
 const musl=await fundMachine(store,linux("x64-musl"));
 expect(musl.outcomes).toEqual(["installed","installed","installed"]);expect(manifestCount(store)).toBe(7);
 const gnu=await fundMachine(store,linux("x64-gnu"));
 expect(gnu.outcomes,"a musl pack is never restored on glibc").toEqual(["installed","installed","installed"]);expect(manifestCount(store)).toBe(10);
 const again=await fundMachine(store,linux("x64-musl"));expect(again.installs).toBe(0);expect(again.outcomes).toEqual(["restored","restored","restored"]);
 const keys=readdirSync(join(store,"v1","fleet","install")).filter(name=>name.endsWith(".json"));
 expect(new Set(keys).size).toBe(10);
 const arches=keys.map(name=>JSON.parse(readFileSync(join(store,"v1","fleet","install",name),"utf8")).runtime.arch).sort();
 expect(arches).toEqual(["arm64","arm64","arm64","arm64","x64-gnu","x64-gnu","x64-gnu","x64-musl","x64-musl","x64-musl"]);
});

test("a damaged pack is a miss and never a partial tree: the scope is installed here, the tree equals a clean install and the fleet pack is repaired",async()=>{
 const store=directory("store"),first=await fundMachine(store,runtime),base=join(store,"v1","fleet","install","blobs");
 const blobs=readdirSync(base).filter(folder=>!folder.startsWith(".")).flatMap(folder=>readdirSync(join(base,folder)).map(name=>join(base,folder,name)));
 const victim=blobs.find(path=>readFileSync(path).length>200)!;writeFileSync(victim,readFileSync(victim).subarray(0,40));
 const second=await fundMachine(store,runtime);
 expect(second.installs,"exactly the scope that owned the damaged blob is installed").toBeGreaterThanOrEqual(1);expect(second.outcomes).toContain("installed");
 for(let index=0;index<3;index++){expect(await scanOf(second.trees[index]!)()).toEqual(await scanOf(first.trees[index]!)());expect(existsSync(join(second.trees[index]!,"node_modules","pkg-59"))).toBe(true);}
 const third=await fundMachine(store,runtime);expect(third.installs,"the repaired pack restores").toBe(0);
});

test("a restored tree that does not qualify is removed, the scope is installed here and published again",async()=>{
 const store=directory("store");await fundMachine(store,runtime);
 const second=await fundMachine(store,runtime,new Map(),new Set([1]));
 expect(second.outcomes).toEqual(["restored","installed","restored"]);expect(second.installs).toBe(1);expect(second.published).toEqual([false,true,false]);
 const clean=directory("clean");populate(clean);writeFileSync(join(clean,"node_modules","scope.txt"),"scope 1");settle(clean);
 expect(await scanOf(second.trees[1]!)()).toEqual(await scanOf(clean)());
});

test("a signed restore over the whole retained Native allocation ends without fallback or deletion under revoked custody",async()=>{
 const store=directory("store"),source=directory("publisher"),whole=directory("funded"),target=join(whole,"j","new"),retained=join(whole,"j",".pdeadbeef","p");
 mkdirSync(target,{recursive:true});mkdirSync(retained,{recursive:true});writeFileSync(join(retained,"old"),Buffer.alloc(65536,7));
 populate(source);
 const linked=["pkg-0","pkg-1"].map(name=>join("node_modules",name,"shared.data")),physical=Buffer.alloc(65536,3);
 const equal=join("node_modules","pkg-2","equal.data"),foreign=join(source,"cache.data"),fromForeign=join("node_modules","pkg-3","cache.data");
 writeFileSync(join(source,linked[0]!),physical);linkSync(join(source,linked[0]!),join(source,linked[1]!));
 writeFileSync(join(source,equal),physical);writeFileSync(foreign,physical);linkSync(foreign,join(source,fromForeign));settle(source);
 expect(await fleetInstallPublishV1(scopeRequest(source,store,0,runtime,0))).toBe(true);
 const request=scopeRequest(target,store,0,runtime,0),maximumBytes=measureNativeDirectoryUsageV1(whole).allocatedBytes;
 const url=new URL("../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts",import.meta.url);
 const tree=ts.createSourceFile("publication.ts",readFileSync(url,"utf8"),ts.ScriptTarget.Latest,true),name="createRepositoryDependencyFleetQualificationV1";
 const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name)!;
 const make=new Function(ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return "+name)();
 const custody=make(()=>undefined),db=new Database(":memory:");let primary:unknown,error:unknown,installed=0,removed=0,bytes=0;
 try{
  try{await fleetInstallScopeV1({...request,check:custody.check,remove:async path=>{custody.check();removed++;await request.remove(path);}},{
   install:async()=>{installed++;},
   qualify:()=>custody.qualify(async()=>{
    bytes=measureNativeDirectoryUsageV1(whole).allocatedBytes;
    try{readNativeStorageFundedArtifactUsageV1({version:1,purpose:"current-artifact-funding-usage",allocation:"c".repeat(32),bytes,maximumBytes,authority:false});}catch(failure){primary=failure;throw failure;}
   }),
  });}catch(failure){error=failure;}
  expect(db.query("select ?1>?2 exceeds").get(bytes,maximumBytes)).toEqual({exceeds:1});
  expect(error).toBe(primary);
  expect({code:(error as any).code,key:(error as any).key,values:(error as any).values}).toEqual({code:"NATIVE_ARTIFACT_FUNDING_EXCEEDED",key:"native-build.storage.actual-whole-artifact-exceeds-its-retained-native",values:{bytes:String(bytes),maximumBytes:String(maximumBytes)}});
  expect([installed,removed]).toEqual([0,0]);
  const allocated=(root:string)=>{
   const [a,b]=linked.map(path=>lstatSync(join(root,path)));
   return db.query("select 512*(?1+case when ?2 then 0 else ?3 end) as bytes").get(a!.blocks,Number(a!.dev===b!.dev&&a!.ino===b!.ino),b!.blocks)as{bytes:number};
  };
  expect(allocated(target).bytes).toBe(allocated(source).bytes);
  expect(lstatSync(join(target,linked[0]!)).ino).toBe(lstatSync(join(target,linked[1]!)).ino);
  expect(lstatSync(join(target,equal)).ino).not.toBe(lstatSync(join(target,linked[0]!)).ino);
  expect(lstatSync(join(target,fromForeign)).nlink).toBe(1);
  expect(readFileSync(join(target,equal))).toEqual(physical);
  expect(existsSync(join(target,"node_modules","pkg-59"))).toBe(true);
  expect(readFileSync(join(retained,"old"))).toEqual(Buffer.alloc(65536,7));
 }finally{db.close();}
});

test("publication compares exact hard link identities before signing",async()=>{
 const scope=directory("identity-owned"),base=join(scope,"node_modules");
 mkdirSync(base);
 const relative=["node_modules/first","node_modules/second"],path=relative.map(item=>join(scope,item)),body="identical content";
 writeFileSync(path[0]!,body);linkSync(path[0]!,path[1]!);
 const observe=()=>{const capture=captureFleetInstallHardlinksV1(scope,()=>{});expect(capture.omit(relative[0]!,lstatSync(path[0]!,{bigint:true}))).toBe(false);expect(capture.omit(relative[1]!,lstatSync(path[1]!,{bigint:true}))).toBe(true);return capture;};
 const read=observe(),proved=await read.prove();
 expect(proved.rows).toHaveLength(1);await proved.recheck();
 rmSync(path[1]!);writeFileSync(path[1]!,body);
 await expect(proved.recheck()).rejects.toThrow("published-install-hard-link-identity-changed");
 await expect(read.prove()).rejects.toThrow("published-install-hard-link-identity-changed");
});

test("linked archive paths reach the installed path boundary before any receiving effects",async()=>{
 const store=directory("store"),base=directory("path-budget"),publisher=join(base,"publisher"),fits=join(base,"boundary0"),tooLong=join(base,"boundary01");
 for(const scope of [publisher,fits,tooLong])mkdirSync(scope);
 populate(publisher);
 const root="node_modules/pkg-1/",first="node_modules/pkg-0/linked";
 const second=root+"x".repeat(256-join(publisher,root,"_").length+1);
 expect(join(fits,second)).toHaveLength(256);expect(join(tooLong,second)).toHaveLength(257);
 writeFileSync(join(publisher,first),"verified");linkSync(join(publisher,first),join(publisher,second));settle(publisher);
 expect(await fleetInstallPublishV1(request(publisher,store))).toBe(true);
 expect(await fleetInstallRestoreV1(request(fits,store))).toBe(true);
 expect(lstatSync(join(fits,first)).ino).toBe(lstatSync(join(fits,second)).ino);
 const stages:string[]=[],receiving=request(tooLong,store);
 expect(await fleetInstallRestoreV1({...receiving,event:event=>stages.push(event.stage)})).toBe(false);
 expect(stages).toEqual(["skip"]);
 expect(existsSync(join(tooLong,"node_modules"))).toBe(false);
},30000);

test("authenticated install indexes refuse forged hard link targets and unsafe aliases",async()=>{
 const store=directory("store"),publisher=directory("publisher"),folder=join(store,"v1","fleet","install");
 populate(publisher);
 const first="node_modules/pkg-0/linked",second="node_modules/pkg-1/linked";
 writeFileSync(join(publisher,first),"authenticated content");linkSync(join(publisher,first),join(publisher,second));settle(publisher);
 const original=request(publisher,store);
 expect(await fleetInstallPublishV1(original)).toBe(true);
 const key=fleetInstallKeyV1(projection,runtime),manifest=(await fleetInstallManifestV1(original.context,key))!;
 const index=(await fleetInstallIndexV1(folder,manifest))!;
 const version=installSchema.definitions.InstallIndex.properties.version.const;
 const admit=new Ajv({strict:false}).compile({$ref:"#/definitions/InstallIndex",definitions:installSchema.definitions});
 expect(index.hardlinks).toEqual([{path:second,target:first,bytes:21,sha256:createHash("sha256").update("authenticated content").digest("hex")}]);
 const ordinary=directory("ordinary");expect(await fleetInstallRestoreV1(request(ordinary,store))).toBe(true);
 expect(lstatSync(join(ordinary,first)).ino).toBe(lstatSync(join(ordinary,second)).ino);
 for(const row of hardlinkCorpus){
  const receiving=directory("receiver"),outside=join(receiving,"outside"),physical=request(receiving,store);
  writeFileSync(outside,"existing content");
  const hardlinks=structuredClone(index.hardlinks) as {path:string;target:string;bytes:number;sha256:string}[];
  const forged=hardlinks[0]!;
  if(row.change==="alias-outside")forged.path="../outside";
  if(row.change==="target-outside")forged.target="outside";
  if(row.change==="symlink-target")forged.target="node_modules/.bin/pkg-3";
  if(row.change==="hash")forged.sha256="0".repeat(64);
  if(row.change==="chain")hardlinks.push({...forged,path:"node_modules/pkg-2/linked",target:second});
  if(row.change==="duplicate")hardlinks.push({...forged});
  if(row.change==="unsafe-case")forged.target="node_modules/../outside";
  const forgedIndex={...index,hardlinks};
  expect(admit(forgedIndex),row.change).toBe(row.schema);
  const bytes=gzipSync(Buffer.from(JSON.stringify(forgedIndex))),digest=createHash("sha256").update(bytes).digest("hex"),file=blobPathOf(folder,digest);
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);
  const edited={...manifest,index:{...manifest.index,sha256:digest,bytes:bytes.length}};
  if(row.resign){
   const origin=manifest.publisher.origin,text=JSON.stringify([version,origin,edited.key,digest,edited.fingerprint,installSchema.definitions.InstallShapeSignedFields.const.map(field=>edited.shape[field as keyof typeof edited.shape]),edited.lock.sha256,edited.projectionSha256,edited.installed,edited.roots,edited.storeRoot]);
   const signed=signFleetDocumentV1(publisher,"cache-write","install-pack",text)!;edited.publisher={origin:signed.origin,signature:signed.signature};
  }
  expect(await fleetInstallRestoreV1(physical,edited),row.change).toBe(false);
  expect(readFileSync(outside,"utf8"),row.change).toBe("existing content");
  expect(existsSync(join(receiving,"node_modules")),row.change).toBe(false);
 }
},30000);

test("a cancellation during a restore propagates, runs no installation and leaves no placed root behind",async()=>{
 const store=directory("store");await fundMachine(store,runtime);
 const generation=directory("cancelled"),base=scopeRequest(generation,store,0,runtime,0);let calls=0,installs=0;
 const cancelled={...base,check:()=>{if(++calls>4)throw Error("cancelled by the caller");}};
 await expect(fleetInstallScopeV1(cancelled,{install:async()=>{installs++;},qualify:async()=>scanOf(generation)()})).rejects.toThrow("cancelled by the caller");
 expect(installs).toBe(0);for(const root of roots)expect(existsSync(join(generation,...root.split("/"))),root).toBe(false);
});

test("the key follows the libc of Linux and stays as it was for macOS and Windows; python computes the same keys",async()=>{
 const base:FleetInstallRuntimeV1={bun:"1.4.2",platform:"linux",arch:"x64",recipeSha256:"d".repeat(64)};
 const glibc=fleetInstallRuntimeV1(base,fleetInstallHostV1("linux","x64",()=>["ld-linux-x86-64.so.2"])),musl=fleetInstallRuntimeV1(base,fleetInstallHostV1("linux","x64",()=>["ld-musl-x86_64.so.1"]));
 expect(glibc.arch).toBe("x64-gnu");expect(musl.arch).toBe("x64-musl");expect(fleetInstallKeyV1(projection,glibc)).not.toBe(fleetInstallKeyV1(projection,musl));
 const mac:FleetInstallRuntimeV1={...base,platform:"darwin",arch:"arm64"},win:FleetInstallRuntimeV1={...base,platform:"win32",arch:"x64"};
 expect(fleetInstallRuntimeV1(mac,fleetInstallHostV1("darwin","arm64"))).toEqual(mac);expect(fleetInstallRuntimeV1(win,fleetInstallHostV1("win32","x64"))).toEqual(win);
 const program="import sys,json,hashlib\nfor row in json.loads(sys.argv[1]):\n print('inst-'+hashlib.sha256(json.dumps(row,separators=(',',':'),ensure_ascii=False).encode()).hexdigest())";
 const rows=[glibc,musl,mac,win].map(item=>[installSchema.definitions.InstallIndex.properties.version.const,projection,item.bun,item.platform,item.arch,item.recipeSha256]);
 expect(await python(program,JSON.stringify(rows))).toEqual([glibc,musl,mac,win].map(item=>fleetInstallKeyV1(projection,item)));
});

test("wiring: the funding producer and the synchronisation build their request with the one builder and the producer restores through the scope law",()=>{
 const library=fileURLToPath(new URL("../../../../../",import.meta.url)),read=(path:string)=>readFileSync(join(library,path),"utf8");
 const storage=read("⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),producer=read("⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts");
 expect(storage).toContain("export async function javascriptDependencyFleetRequestV1");expect(storage.match(/javascriptDependencyFleetRequestV1\(/gu)?.length).toBeGreaterThanOrEqual(2);
 expect(storage).toContain("fleetInstallRuntimeV1(");
 expect(producer).toContain("javascriptDependencyFleetRequestV1(");expect(producer).toContain("fleetInstallScopeV1(");
 expect(producer.indexOf("fleetInstallScopeV1(")).toBeLessThan(producer.indexOf("publishRepositoryDependencyProducedExportsV1(workspace,root,row"));
});


test("publication reads relocatability and the portable fingerprint in one metadata walk",async()=>{
 const path=await import("node:path"),fs=await import("node:fs/promises"),source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("install.ts",source,ts.ScriptTarget.Latest,true);
 const body=(name:string)=>{const node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);expect(node,name).toBeDefined();return node!.getText(tree);};
 const publish=body("fleetInstallPublishV1");
 expect(publish).not.toContain("fleetInstallFingerprintV1(");
 expect(publish.indexOf("inspectFleetInstallMetadataV1(")).toBeGreaterThan(publish.indexOf("await request.scan()"));
 expect(publish.indexOf("inspectFleetInstallMetadataV1(")).toBeLessThan(publish.indexOf("planFleetInstallPackV1("));
 const code=ts.transpileModule([body("inspectFleetInstallMetadataV1"),"return inspectFleetInstallMetadataV1"].join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const row of metadataCorpus){
  const owner=directory("metadata"),generation=join(owner,"generation"),storage=join(owner,"store"),outside=join(owner,"outside"),installed=join(generation,"node_modules"),physical=join(generation,"physical");
  for(const root of [storage,outside,join(row.rootAlias?physical:installed,"pkg")])mkdirSync(root,{recursive:true});
  if(row.rootAlias)symlinkSync(physical,installed,process.platform==="win32"?"junction":"dir");
  writeFileSync(join(storage,"index.js"),"shared");
  writeFileSync(join(outside,"index.js"),"external");
  writeFileSync(join(installed,"pkg","index.js"),"module.exports=1");
  symlinkSync(row.target.replace("{store}",storage).replace("{outside}",outside),join(installed,"link"));
  const reads=new Map<string,number>(),charge=(kind:string,name:string)=>{const key=kind+" "+name;reads.set(key,(reads.get(key)??0)+1);};
  const metadata=new Function("createHash","fleetInstallLinkBindingV1","fleetInstallLinkTextV1","join","posix","lstat","readdir","readlink",code)(createHash,fleetInstallLinkBindingV1,fleetInstallLinkTextV1,path.join,path.posix,async(name:string)=>{charge("stat",name);return fs.lstat(name);},async(name:string)=>{charge("list",name);return fs.readdir(name);},async(name:string)=>{charge("link",name);return fs.readlink(name);});
  const actual=await metadata(generation,["node_modules"],storage,()=>{},process.platform,true);
  const expectedBad=row.bad;
  expect(actual.bad??null,row.id).toBe(expectedBad);
  expect([...reads.values()].every(count=>count===1),row.id).toBe(true);
  if(expectedBad===null){
   expect(reads.size,row.id).toBe(7);
   const [independent]=await python(`import hashlib,os,stat,sys,json
root,store,platform=json.loads(sys.argv[1])
rows=["r node_modules"]
def walk(directory,relative):
 for name in sorted(os.listdir(directory)):
  current=os.path.join(directory,name)
  child=relative+"/"+name
  info=os.lstat(current)
  if stat.S_ISLNK(info.st_mode):
   target=os.readlink(current)
   if platform=="win32":
    if target.startswith((chr(92)*2+"?"+chr(92),chr(92)+"??"+chr(92))):target=target[4:]
    target=target.replace(chr(92),"/")
   rows.append("l "+child+" "+("<store>"+target[len(store):] if target.startswith(store+"/") else target))
  elif stat.S_ISDIR(info.st_mode):
   rows.append("d "+child)
   walk(current,child)
  else: rows.append("f "+child+" "+str(info.st_size)+" "+str(int(bool(info.st_mode&0o111))))
walk(os.path.join(root,"node_modules"),"node_modules")
print(hashlib.sha256(chr(10).join(rows).encode()).hexdigest())`,JSON.stringify([generation,fleetInstallLinkTextV1(storage),process.platform]));
   expect(actual.fingerprint,row.id).toBe(independent);
   expect(await fleetInstallFingerprintV1(generation,["node_modules"],storage,()=>{}),row.id).toBe(independent);
  }
 }
});

const fakeFleet=(generation:string,store:string,awaitState:string,step:number)=>{
 let clock=Date.now(),polls=0;const events:FleetInstallEventV1[]=[];
 const fetch=(async(url:string|URL|Request)=>{const text=String(url);if(text.includes("/await")){polls++;clock+=step;return Response.json({state:awaitState});}return Response.json({state:"held"},{status:409});}) as unknown as typeof globalThis.fetch;
 const base=request(generation,store);
 return {events,polls:()=>polls,request:{...base,context:fleetFetchContextV1({},generation,{storeRoot:store,freeSpace:ample,remote:{endpoint:"http://fleet.invalid",instance:"main",token:"t",authenticated:true},fetch,now:()=>clock}),event:(event:FleetInstallEventV1)=>events.push(event)} as FleetInstallRequestV1};
};

test("a claim that is held and a store that lists the output without a restorable record ends the wait at once and builds locally",async()=>{
 const one=directory("one"),fleet=fakeFleet(one,directory("store"),"stored",1000),started=performance.now();
 const acquired=await fleetInstallAcquireV1(fleet.request);
 expect(acquired.restored).toBe(false);expect(fleet.polls()).toBe(1);expect(performance.now()-started).toBeLessThan(5000);
 expect(fleet.events.filter(event=>event.stage==="wait").length).toBe(1);
 expect(fleet.events.filter(event=>event.stage==="fallback").map(event=>event.detail)).toEqual(["stored-unrestorable"]);
});

test("a claimant that never delivers is waited for at most the schema bound, the notice is throttled and the acquisition then builds locally",async()=>{
 const one=directory("one"),fleet=fakeFleet(one,directory("store"),"timeout",FLEET_FETCH_POLICY_V1.installAwaitMilliseconds);
 const acquired=await fleetInstallAcquireV1(fleet.request);
 const bound=Math.ceil(FLEET_FETCH_POLICY_V1.installWaitMaximumMilliseconds/FLEET_FETCH_POLICY_V1.installAwaitMilliseconds)+1;
 expect(acquired.restored).toBe(false);expect(fleet.polls()).toBeLessThanOrEqual(bound);
 const waits=fleet.events.filter(event=>event.stage==="wait"),notices=Math.ceil(FLEET_FETCH_POLICY_V1.installWaitMaximumMilliseconds/FLEET_FETCH_POLICY_V1.installWaitNoticeMilliseconds)+1;
 expect(waits.length).toBeGreaterThanOrEqual(2);expect(waits.length).toBeLessThanOrEqual(notices);expect(waits.length).toBeLessThan(fleet.polls());
 expect(fleet.events.filter(event=>event.stage==="fallback").map(event=>event.detail)).toEqual(["wait-exceeded"]);
});

const listing=async(body:()=>Promise<void>):Promise<string[]>=>{
 const listed:string[]=[],real=fsPromises.readdir,spy=spyOn(fsPromises,"readdir").mockImplementation(((path:string,options?:never)=>{listed.push(String(path));return real(path,options);}) as typeof fsPromises.readdir);
 try{await body();}finally{spy.mockRestore();}
 return listed;
};
const roomed=(generation:string,store:string,freeSpace:()=>Promise<any>,events:FleetInstallEventV1[]=[]):FleetInstallRequestV1=>{
 const base=request(generation,store);
 return {...base,context:fleetFetchContextV1({},generation,{storeRoot:store,remote:undefined,freeSpace}),event:event=>events.push(event)};
};
const freeOf=(freeBytes:number|null)=>async()=>freeBytes===null?{known:false as const,reason:"unreadable" as const,detail:"EIO"}:{...await ample(),availableBytes:freeBytes};

test("publishing leaves outdated states and unnamed old blobs alone and never lists the blob folder",async()=>{
 const store=directory("kept"),folder=join(store,"v1","fleet","install");
 for(let index=0;index<FLEET_FETCH_POLICY_V1.installKeepStates+1;index++){
  const generation=directory(`k${index}`);populate(generation,3);writeFileSync(join(generation,"node_modules","state.txt"),String(index));
  expect(await fleetInstallPublishV1({...request(generation,store),projectionSha256:index.toString(16).padStart(64,"2")})).toBe(true);
 }
 const unnamed=join(folder,"blobs","ab","ab".repeat(32));mkdirSync(dirname(unnamed),{recursive:true});writeFileSync(unnamed,"old");utimesSync(unnamed,1_700_000_000,1_700_000_000);
 const manifests=readdirSync(folder).filter(name=>name.endsWith(".json")),generation=directory("publisher");populate(generation,3);
 const listed=await listing(async()=>{expect(await fleetInstallPublishV1(request(generation,store))).toBe(true);});
 expect(listed.some(path=>path.startsWith(generation)),"the spy sees the listings of a publish").toBe(true);
 expect(listed.filter(path=>path.startsWith(folder))).toEqual([]);
 expect(readdirSync(folder).filter(name=>name.endsWith(".json")).length).toBe(manifests.length+1);
 expect(existsSync(unnamed)).toBe(true);
});

test("a publication finds room exactly when the vectors and the independent Python model say so, and a skipped one scans, lists and creates nothing",async()=>{
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"publish-room.py"),join(import.meta.dir,"publish-room-vectors.json")]).stdout.toString()) as Record<string,boolean>;
 expect<number>(roomVectors.floorBytes).toBe(installSchema.definitions.Policy.const.installPublishFloorBytes);
 for(const row of roomVectors.cases){
  expect(oracle[row.id],row.id).toBe(row.publishes);
  const store=directory("room"),generation=directory("roomy"),events:FleetInstallEventV1[]=[];populate(generation,3);
  const base=roomed(generation,store,freeOf(row.freeBytes),events);let scans=0,published=false;
  const listed=await listing(async()=>{published=await fleetInstallPublishV1({...base,scan:()=>{scans++;return base.scan();}});});
  expect(published,row.id).toBe(row.publishes);expect(existsSync(join(store,"v1","fleet")),row.id).toBe(row.publishes);
  if(row.publishes)continue;
  expect([scans,listed.length],row.id).toEqual([0,0]);
  const said=events.find(event=>event.stage==="skip")!.detail;
  for(const part of ["no room to publish","kein Platz","44.0 GiB",row.freeBytes===null?"EIO":`${(row.freeBytes/2**30).toFixed(1)} GiB`])expect(said,row.id).toContain(part);
 }
});

test("a free-space port that fails skips the publication",async()=>{
 const store=directory("room-fails"),generation=directory("roomy");populate(generation,3);
 expect(await fleetInstallPublishV1(roomed(generation,store,async()=>{throw Error("ESTALE");}))).toBe(false);
 expect(existsSync(join(store,"v1","fleet"))).toBe(false);
});

test("the host answers the free space of a store whose install folder does not exist yet",async()=>{
 const store=directory("room-host"),generation=directory("roomy");populate(generation,3);const events:FleetInstallEventV1[]=[];
 const base=request(generation,store),published=await fleetInstallPublishV1({...base,context:fleetFetchContextV1({},generation,{storeRoot:store,remote:undefined}),event:event=>events.push(event)});
 const said=events.find(event=>event.stage==="skip")?.detail??"";
 expect(published||said.includes("bytes free")||said.includes("GiB free"),said).toBe(true);expect(said).not.toContain("cannot be read");
});

test("a seed counts a publication that finds no room neither as published nor as failed",async()=>{
 const store=directory("room-seed"),generation=directory("roomy"),events:FleetInstallEventV1[]=[];populate(generation,3);
 expect(await fleetInstallSeedV1([roomed(generation,store,freeOf(0),events)])).toEqual({published:0,present:0,failed:0});
 expect(events.map(event=>event.stage)).toContain("skip");expect(existsSync(join(store,"v1","fleet"))).toBe(false);
});

type RoomCase=Readonly<{name:string;rooms:readonly (boolean|null)[];claims:readonly string[];awaits:readonly string[];expect:Readonly<{claims:number;awaits:number;left:boolean}>}>;
const fleetOf=(claims:readonly string[],awaits:readonly string[])=>{
 const calls={claims:0,awaits:0,releases:0},pick=(rows:readonly string[],at:number)=>rows[Math.min(at,rows.length-1)]!;
 const fetch=(async(url:string|URL)=>{
  const path=new URL(String(url)).pathname;
  if(path.endsWith("/release")){calls.releases++;return Response.json({state:"released"});}
  if(path.endsWith("/await"))return Response.json({state:pick(awaits,calls.awaits++)});
  if(path.includes("/claim/")){const state=pick(claims,calls.claims++);return Response.json({state},{status:state==="granted"?200:409});}
  return new Response(null,{status:404});
 }) as typeof globalThis.fetch;
 return {calls,fetch};
};
const waiting=(generation:string,store:string,fetch:typeof globalThis.fetch,freeSpace:()=>Promise<any>,events:FleetInstallEventV1[]):FleetInstallRequestV1=>({...request(generation,store),event:event=>events.push(event),context:fleetFetchContextV1({},generation,{storeRoot:store,remote:{endpoint:"http://fleet.invalid",instance:"main",token:"t",authenticated:true},fetch,freeSpace})});

test("a machine takes a claim and waits only while the store has room, as the vectors and the independent Python model say",async()=>{
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"claim-loop.py"),join(import.meta.dir,"claim-loop-vectors.json")]).stdout.toString()) as unknown[];
 for(const [index,row] of (claimVectors.room as unknown as RoomCase[]).entries()){
  expect(oracle[index],row.name).toEqual(row.expect);
  const store=directory("claim-room"),generation=directory("claim-waiter"),events:FleetInstallEventV1[]=[],fleet=fleetOf(row.claims,row.awaits);let asked=0;
  const room=async()=>{const has=row.rooms[Math.min(asked++,row.rooms.length-1)];return has===null?await freeOf(null)():await freeOf(has?2**45:0)();};
  const acquired=await fleetInstallAcquireV1(waiting(generation,store,fleet.fetch,room,events)),skipped=events.filter(event=>event.stage==="skip");
  expect({claims:fleet.calls.claims,awaits:fleet.calls.awaits,left:skipped.length>0},row.name).toEqual(row.expect);
  expect(acquired.restored,row.name).toBe(false);
  if(row.expect.left){expect(skipped.length,row.name).toBe(1);expect(skipped[0]!.detail,row.name).toContain("no room to publish");}
  await acquired.release();
  expect(fleet.calls.releases,row.name).toBe(row.expect.left?0:1);
 }
},60_000);

test("a published package is still restored when the store has no room, without a claim",async()=>{
 const store=directory("claim-restore"),source=directory("claim-source"),target=directory("claim-target"),events:FleetInstallEventV1[]=[],fleet=fleetOf(["held"],["held"]);populate(source,3);
 expect(await fleetInstallPublishV1(request(source,store))).toBe(true);
 expect((await fleetInstallAcquireV1(waiting(target,store,fleet.fetch,freeOf(0),events))).restored).toBe(true);
 expect(fleet.calls).toEqual({claims:0,awaits:0,releases:0});
});

test("a second publication of the same key writes nothing, also when the store has no room left",async()=>{
 const store=directory("twice"),generation=directory("twice-source");populate(generation,3);
 expect(await fleetInstallPublishV1(request(generation,store))).toBe(true);
 const files=()=>(readdirSync(store,{recursive:true}) as string[]).sort().map(path=>{const facts=lstatSync(join(store,path));return `${path} ${facts.isDirectory()?0:facts.size} ${facts.isDirectory()?0:facts.mtimeMs}`;}),events:FleetInstallEventV1[]=[],again=roomed(generation,store,freeOf(0),events),before=files();
 expect(await fleetInstallPublishV1(again)).toBe(true);
 expect(events).toEqual([{stage:"skip",detail:"published"}]);
 expect(files()).toEqual(before);
});

const packedUnits=async(generation:string,store:string):Promise<{path:string;sha256:string}[]>=>{
 const base=request(generation,store);expect(await fleetInstallPublishV1({...base,projectionSha256:createHash("sha256").update(generation).digest("hex")})).toBe(true);
 const folder=join(store,"v1","fleet","install"),key=fleetInstallKeyV1(createHash("sha256").update(generation).digest("hex"),runtime),manifest=JSON.parse(readFileSync(join(folder,key+".json"),"utf8"));
 return [...(await fleetInstallIndexV1(folder,manifest))!.units];
};
const LONG="n".repeat(120)+".js",EMOJI="🧰️ tool.js";
const equalFiles:readonly (readonly [string,string,number])[]=[["index.js","module.exports=1;\n".repeat(9000),0o644],["bin/run","#!/bin/sh\n",0o755],["private.txt","p",0o600],[EMOJI,"emoji",0o664],[LONG,"long",0o644],[`${"d".repeat(60)}/${"e".repeat(60)}/deep.js`,"deep",0o644],["empty","",0o644],[".DS_Store","finder",0o644],["._meta","apple",0o644],["cafe\u0301.txt","decomposed",0o644]];
const equalTree=(label:string,order:readonly number[],at:number)=>{
 const generation=directory(label),pack=join(generation,"node_modules","pkg");for(const root of roots)mkdirSync(join(generation,...root.split("/")),{recursive:true});
 for(const index of order){const [name,body,mode]=equalFiles[index]!,path=join(pack,...name.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,body);chmodSync(path,mode);utimesSync(path,at,at);}
 mkdirSync(join(pack,"hollow"));linkSync(join(pack,"index.js"),join(pack,"twin.js"));mkdirSync(join(generation,"node_modules",".bin"));symlinkSync("../pkg/bin/run",join(generation,"node_modules",".bin","run"));
 return generation;
};

test("the same package written at another time and in another order packs to the same blob, without variable header fields",async()=>{
 const store=directory("equal"),order=equalFiles.map((_,index)=>index),first=await packedUnits(equalTree("equal-a",order,1_600_000_000),store),second=await packedUnits(equalTree("equal-b",[...order].reverse(),1_700_000_000),store);
 expect(second).toEqual(first);
 const unit=first.find(row=>row.path==="node_modules/pkg")!,bytes=readFileSync(blobPathOf(join(store,"v1","fleet","install"),unit.sha256));
 expect([...bytes.subarray(0,10)]).toEqual([31,139,8,0,0,0,0,0,4,255]);
});

test("modes, empty folders, links and long and emoji names survive pack and restore, and an independent reader sees the same content",async()=>{
 const store=directory("equal-restore"),source=equalTree("equal-source",equalFiles.map((_,index)=>index),1_600_000_000),target=directory("equal-target"),units=await packedUnits(source,store),folder=join(store,"v1","fleet","install");
 const seen=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"equal-blobs.py"),...units.map(unit=>blobPathOf(folder,unit.sha256))]).stdout.toString()) as Record<string,[string,number,number,number,number,string,string]>;
 for(const [name,body,mode] of equalFiles)expect(seen[`node_modules/pkg/${name}`],name).toEqual(["file",mode&0o111?0o755:0o644,499162500,0,0,"",createHash("sha256").update(body).digest("hex")]);
 expect(seen["node_modules/pkg/hollow"]!.slice(0,3)).toEqual(["dir",0o755,499162500]);
 const restoring={...request(target,store),projectionSha256:createHash("sha256").update(source).digest("hex")},started=Date.now();
 expect(await fleetInstallRestoreV1(restoring)).toBe(true);
 const pack=join(target,"node_modules","pkg");
 for(const [name,body,mode] of equalFiles){const path=join(pack,...name.split("/"));expect(readFileSync(path,"utf8"),name).toBe(body);expect(lstatSync(path).mode&0o111,name).toBe(mode&0o111);expect(lstatSync(path).mtimeMs,"a restored file is as new as its restore").toBeGreaterThan(started-60_000);}
 expect(lstatSync(join(pack,"hollow")).isDirectory()).toBe(true);
 expect(readlinkSync(join(target,"node_modules",".bin","run"))).toBe("../pkg/bin/run");
 expect(lstatSync(join(pack,"twin.js")).ino).toBe(lstatSync(join(pack,"index.js")).ino);
});

test("a tree that changes while it is packed is not published",async()=>{
 const store=directory("changed"),generation=directory("changed-source"),events:FleetInstallEventV1[]=[];populate(generation,3);
 const published=await fleetInstallPublishV1({...request(generation,store),event:event=>events.push(event),progress:row=>{if(row.units===row.unitsTotal)rmSync(join(generation,"node_modules","pkg-1","index.js"),{force:true});}});
 expect(published).toBe(false);
 expect(events.filter(event=>event.stage==="skip").at(-1)!.detail).toContain("changed while it was packed");
 expect(readdirSync(join(store,"v1","fleet","install")).filter(name=>name.endsWith(".json"))).toEqual([]);
});

test("a restore refused for its entry count names what lies outside the packed roots, as the publication did",async()=>{
 const store=directory("outside"),source=directory("outside-source"),target=directory("outside-target"),published:FleetInstallEventV1[]=[],refused:FleetInstallEventV1[]=[];populate(source,3);
 writeFileSync(join(source,"postinstall.log"),"x");
 expect(await fleetInstallPublishV1({...request(source,store),event:event=>published.push(event)})).toBe(true);
 const base=request(target,store),scan=base.scan;
 expect(await fleetInstallRestoreV1({...base,event:event=>refused.push(event),scan:async()=>{const shape=await scan();return {...shape,entries:shape.entries-1};}})).toBe(false);
 const outside=(events:FleetInstallEventV1[])=>events.find(event=>event.detail.includes("outside the packed roots"))?.detail??"";
 expect(outside(published)).toContain("postinstall.log");
 expect(outside(refused)).toContain("bun.lock");expect(outside(refused)).not.toContain("postinstall.log");
});
