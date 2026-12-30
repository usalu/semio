/** 📏️ Contract: the store counts the space a file takes beside its content bytes, and limits, marks, collections and "freed" decide by the space taken; the oracle is `os.stat` in Python. */
import {afterAll,describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {casSpaceTakenV1} from "../🟦️.ts";
import {collectCasV1,readCasCensusV1,readCasUsageHintV1,recordCasMeasurementV1} from "../../🧹️collector/🟦️.ts";
import {collectCasSlicesV1,casSliceStatePathV1} from "../../✂️slice/🟦️.ts";
import {casUsageV1} from "../../🗃️store/📏️usage/🟦️.ts";
import {remeasureStaleCasUsageV1} from "../../📏️remeasure/🟦️.ts";
import {createCasStoreV1} from "../../🗃️store/🟦️.ts";
import {reclaimCasObjectsV1} from "../../🪦️reclaim/🟦️.ts";
import {casHoldersUsageV1} from "../../🫂️holders/🟦️.ts";
import {casPinnedBytesSinceV1,pinCasV1} from "../../📌️pins/🟦️.ts";
import {runCasCommandV1} from "../../⌨️command/🟦️.ts";
import {CAS_POLICY_V1,type CasPolicyV1} from "../../🧬️schema/🟦️.ts";

const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),scratch:string[]=[];
const directory=(label:string)=>{mkdirSync(base,{recursive:true});const path=mkdtempSync(join(base,`cas-space-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=(request:unknown)=>{const run=Bun.spawnSync([process.env.SEMIO_TEST_PYTHON_BINARY??"python3","-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(JSON.stringify(request))});if(run.exitCode!==0)throw Error(run.stderr.toString());return JSON.parse(run.stdout.toString()) as {rule:number[];files:{size:number;taken:number}[];plan:{evicted:number[];left:number}|null};};
const file=(path:string,written:number,size:number)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(written,1));if(size!==written)truncateSync(path,size);return path;};
const holes=(()=>{const path=file(join(directory("probe"),"sparse"),4096,8388608);return casSpaceTakenV1(lstatSync(path))<8388608;})();
const room=(paths:readonly string[])=>python({paths}).files.reduce((sum,row)=>sum+row.taken,0);
const content=(paths:readonly string[])=>paths.reduce((sum,path)=>sum+lstatSync(path).size,0);
const digest=(index:number)=>createHash("sha256").update(`object ${index}`).digest("hex");
const policyOf=(capBytes:number):CasPolicyV1=>({...CAS_POLICY_V1,capBytes,minimumCapBytes:1,minAgeMs:0,sliceMilliseconds:60000,sliceShards:64});
const objects=(count:number,written:number,size:number)=>{
 const root=directory("store"),start=Date.now()-3_600_000;
 const rows=Array.from({length:count},(_,id)=>{const hash=digest(id),path=file(join(root,"v1","o",hash.slice(0,2),hash.slice(2)),written,size),at=new Date(start+id*1000);utimesSync(path,at,at);return{id,hash,path,access:start+id*1000};});
 return{root,rows,paths:rows.map(row=>row.path),hashes:rows.map(row=>row.hash)};
};
const present=(paths:readonly string[])=>paths.filter(path=>existsSync(path));
const measureSchema=new Ajv().compile(schema.definitions.Measure);

test("the rule answers the language-neutral rows like the independent model",()=>{
 const rows=fixture.rule.map(row=>({size:row.size,blocks:row.blocks,platform:row.platform}));
 expect(rows.map(row=>casSpaceTakenV1({size:row.size,...row.blocks===null?{}:{blocks:row.blocks}},row.platform))).toEqual(fixture.rule.map(row=>row.taken));
 expect(python({rule:rows}).rule).toEqual(fixture.rule.map(row=>row.taken));
});

test("real dense, sparse, empty and one byte files take what os.stat says",()=>{
 const root=directory("files"),paths=fixture.files.map(row=>file(join(root,row.name),row.written,row.size)),oracle=python({paths}).files;
 expect(paths.map(path=>casSpaceTakenV1(lstatSync(path)))).toEqual(oracle.map(row=>row.taken));
 expect(paths.map(path=>lstatSync(path).size)).toEqual(fixture.files.map(row=>row.size));
 if(holes){const sparse=fixture.files.findIndex(row=>row.name==="sparse");expect(oracle[sparse]!.taken).toBeLessThan(oracle[sparse]!.size);}
});

test.skipIf(process.platform!=="darwin")("a file compressed by the file system keeps its content size and takes less",()=>{
 const root=directory("compressed"),plain=file(join(root,"plain"),fixture.compressed.written,fixture.compressed.written),packed=join(root,"packed");
 expect(Bun.spawnSync(["/usr/bin/ditto","--noclone","--hfsCompression",plain,packed]).exitCode).toBe(0);
 const info=lstatSync(packed);
 expect(info.size).toBe(fixture.compressed.written);
 expect(casSpaceTakenV1(info)).toBeLessThan(info.size/2);
 expect(casSpaceTakenV1(info)).toBe(python({paths:[packed]}).files[0]!.taken);
});

test("the usage of a store carries both measures",async()=>{
 const{root,paths}=objects(3,1,1),usage=await casUsageV1(root);
 expect(usage).toEqual({objects:3,bytes:room(paths),contentBytes:3});
 expect(measureSchema({bytes:usage.bytes,contentBytes:usage.contentBytes})).toBe(true);
});

for(const row of fixture.stores)test.skipIf(row.written!==row.size&&!holes)(`a collection decides by the space taken: ${row.name}`,async()=>{
 const{root,rows,paths}=objects(row.objects,row.written,row.size),policy=policyOf(row.capBytes),before=room(paths),taken=python({paths}).files;
 const plan=python({plan:{files:rows.map(one=>({id:one.id,access:one.access,taken:taken[one.id]!.taken})),capBytes:row.capBytes,high:policy.highWatermark,low:policy.lowWatermark}}).plan!;
 if(row.size>row.written)expect(content(paths)).toBeGreaterThan(row.capBytes);
 const result=await collectCasV1({root,policy}),left=present(paths),after=room(left);
 expect(rows.filter(one=>!existsSync(one.path)).map(one=>one.id)).toEqual(plan.evicted);
 expect(result.evicted>0).toBe(row.evicts);
 expect(result.freedBytes).toBe(before-after);
 expect(after).toBe(plan.left);
 if(row.evicts)expect(after).toBeLessThanOrEqual(row.capBytes*policy.lowWatermark);
 const census=(await readCasCensusV1(root))!,hint=(await readCasUsageHintV1(root))!;
 expect({bytes:census.bytes,contentBytes:census.contentBytes}).toEqual({bytes:after,contentBytes:content(left)});
 expect({bytes:hint.bytes,contentBytes:hint.contentBytes}).toEqual({bytes:after,contentBytes:content(left)});
});

test("reclaim, holders and pins count the space taken",async()=>{
 const{root,paths,hashes}=objects(4,1,1),policy=policyOf(2**30),one=room(paths.slice(0,1));
 await pinCasV1(root,policy,"reader",hashes.slice(0,2),600000,Date.now());
 const usage=await casHoldersUsageV1(root,policy,Date.now());
 expect(usage.rows.map(row=>row.bytes)).toEqual([2*one]);
 expect(usage.referencedBytes).toBe(2*one);
 expect(await casPinnedBytesSinceV1(root,policy,0,new Set(),Date.now(),2**30)).toBe(2*one);
 const before=room(paths),freed=await reclaimCasObjectsV1({root,policy,objectPath:hash=>join(root,"v1","o",hash.slice(0,2),hash.slice(2))},hashes);
 expect(freed.entries).toBe(2);
 expect(freed.bytes).toBe(before-room(present(paths)));
});

test("a put accounts what the placed file takes, not what was sent",async()=>{
 const accounted:number[]=[],guard={admit:async()=>({action:"admit",reason:"fits"}),account:(bytes:number)=>{accounted.push(bytes);},relieve:()=>{}} as unknown as NonNullable<NonNullable<Parameters<typeof createCasStoreV1>[0]>["guard"]>;
 const store=createCasStoreV1({root:directory("put"),guard}),stored=await store.put(new Uint8Array([7]));
 expect(stored.size).toBe(1);
 expect(accounted).toEqual([room([store.objectPath(stored.hash)])]);
 expect((await store.get(stored.hash))!.size).toBe(1);
});

describe.skipIf(!holes)("a store written before the two measures",()=>{
 const sparse=()=>objects(12,4096,4194304);
 const slice=(root:string,capBytes:number)=>collectCasSlicesV1({root,policy:policyOf(capBytes),say:()=>{}});
 test("a saved figure in content bytes evicts nothing, with and without a saved pass",async()=>{
  const{root,paths}=sparse(),total=content(paths),cap=room(paths)*4;
  writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:total,atMs:Date.now()-5000}));
  writeFileSync(casSliceStatePathV1(root),JSON.stringify({version:1,cursor:0,passNeedBytes:total,passFreedBytes:0,lastPassAtMs:0,lastPassFreedBytes:-1,estimateBytes:total,estimateAtMs:Date.now()}));
  expect((await slice(root,cap)).evicted).toBe(0);
  expect(present(paths).length).toBe(paths.length);
 });
 test("the next measurement replaces it with both measures",async()=>{
  const{root,paths}=sparse(),total=content(paths);
  writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:total,atMs:Date.now()-5000}));
  const usage=await casUsageV1(root),at=Date.now();
  expect(await recordCasMeasurementV1(root,usage,at)).toBe(true);
  expect(await readCasUsageHintV1(root)).toEqual({bytes:room(paths),contentBytes:total,atMs:at});
 });
 test("a young figure without content bytes is measured again at once, one with both measures is not",async()=>{
  const{root,paths}=sparse(),now=Date.now();
  writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:content(paths),atMs:now-1000}));
  expect(await remeasureStaleCasUsageV1(root,now)).toBe(true);
  expect((await readCasUsageHintV1(root))!.bytes).toBe(room(paths));
  expect(await remeasureStaleCasUsageV1(root,now+1000)).toBe(false);
 });
 test("a figure with both measures above the cap still evicts by the space taken",async()=>{
  const{root,paths}=sparse(),cap=Math.floor(room(paths)/2);
  writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:room(paths),contentBytes:content(paths),atMs:Date.now()-5000}));
  const before=room(paths),result=await slice(root,cap);
  expect(result.evicted).toBeGreaterThan(0);
  expect(result.freedBytes).toBe(before-room(present(paths)));
 });
});

test("the status shows both measures in English and German, and says when the content was not measured",async()=>{
 const{root}=objects(2,1,1),workspace=directory("workspace"),environment={SEMIO_CAS_ROOT:root,HOME:directory("home")};
 const status=async(...flags:string[])=>{const lines:string[]=[];expect(await runCasCommandV1(["status",...flags],{workspace,environment,write:line=>lines.push(line),partition:()=>undefined},{signal:new AbortController().signal,progress:async()=>{}})).toBe(0);return lines.join("\n");};
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:3*2**30,atMs:Date.now()}));
 expect(await status("--language=en")).toContain("content not measured yet");
 expect(JSON.parse(await status("--json","--language=en")).contentBytes).toBeUndefined();
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:3*2**30,contentBytes:21*2**30,atMs:Date.now()}));
 expect(await status("--language=en")).toContain("3 GiB taken on disk, 21 GiB of content");
 expect(await status("--language=de")).toContain("3 GiB auf dem Datenträger belegt, 21 GiB Inhalt");
 expect(JSON.parse(await status("--json","--language=de"))).toMatchObject({bytes:3*2**30,contentBytes:21*2**30,lastCollection:{bytes:3*2**30,contentBytes:21*2**30}});
});
