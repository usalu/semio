/** 🧿️ Contract: a verified dependency walk record is reused only when the lane, the verifier, the dependency generation, the installer environment and every ready receipt are exactly those it was recorded for; absence, damage and any difference mean the complete walk. The cases are the language-agnostic fixture; an independent Python and SQLite oracle derives the same verdicts and the same coverage counts from the fixture and the schema alone.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotLaneIdentityV1} from "../../../../../../🏗️build/📸️snapshot/📌️read/🟦️.ts";
import {VERIFIED_WALK_PROTOCOL_V1 as protocol,VERIFIED_WALK_TEXTS_V1 as texts,verifiedWalkFileV1,verifiedWalkJudgeV1,verifiedWalkLineV1,verifiedWalkParseV1,verifiedWalkReadV1,verifiedWalkRecordOfV1,verifiedWalkReuseV1,verifiedWalkSealV1,verifiedWalkUncoveredV1,verifiedWalkWriteV1,type VerifiedWalkLiveV1,type VerifiedWalkReasonV1,type VerifiedWalkRecordV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;stored:string;live?:Readonly<{key?:Record<string,unknown>;producer?:string;ready?:Record<string,string|null>;bindings?:Record<string,string|null>}>;expect:Readonly<{status:string;reason?:string}>}>;
type Mutable=Record<string,any>;

const scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const scratch=()=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"walk-")));scratches.push(path);return path;};
const run=Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","🧬️schema","🔣️.json")]);
const oracle=JSON.parse(run.stdout.toString()||"{}") as {verdicts:Record<string,unknown>;coverage:Record<string,number>};
const base=fixture.base as Mutable,{producerSha256:_,...liveKey}=base.key as Mutable;

const storedOf=(kind:string):Uint8Array|undefined=>{
 if(kind==="absent")return undefined;
 const body=structuredClone({version:1,purpose:"verified-dependency-walk",key:base.key,result:base.result}) as Mutable;
 if(kind==="corrupt-schema")body.key.extra=1;
 if(kind==="corrupt-bindings")body.result.bindings=body.result.bindings.slice(0,1);
 if(kind==="corrupt-receipts")body.result.receipts=body.result.receipts.slice(0,1);
 const record=structuredClone(verifiedWalkSealV1(body as never)) as Mutable;
 if(kind==="corrupt-seal")record.result.counts.paths+=1;
 const text=JSON.stringify(record);
 return Buffer.from(kind==="corrupt-json"?text.slice(0,-9):text);
};
const liveOf=(row:Case):VerifiedWalkLiveV1=>{
 const ready={...base.live.ready,...row.live?.ready} as Record<string,string|null>,links={...base.live.bindings,...row.live?.bindings} as Record<string,string|null>;
 return {key:{...liveKey,...row.live?.key} as VerifiedWalkLiveV1["key"],producer:()=>row.live?.producer??base.live.producer,ready:async item=>ready[item.scope]??undefined,bindings:item=>links[item.scope]??undefined};
};
const shown=(verdict:Awaited<ReturnType<typeof verifiedWalkReuseV1>>)=>verdict.status==="hit"?{status:"hit"}:{status:"miss",reason:verdict.reason};

test("the oracle ran",()=>{expect(run.exitCode).toBe(0);expect(Object.keys(oracle.verdicts).length).toBe(fixture.cases.length);});

for(const row of fixture.cases as unknown as readonly Case[])test(row.name,async()=>{
 const verdict=shown(await verifiedWalkReuseV1(()=>storedOf(row.stored),liveOf(row)));
 expect(verdict).toEqual(row.expect);
 expect(oracle.verdicts[row.name]).toEqual(row.expect);
});

test("a hit carries the recorded result and the key order names every reason",async()=>{
 const verdict=await verifiedWalkReuseV1(()=>storedOf("valid"),liveOf(fixture.cases[0] as unknown as Case));
 expect(verdict.status==="hit"&&verdict.record.result.counts).toEqual(base.result.counts);
 for(const field of protocol.keyOrder)expect(Object.keys(texts.en)).toContain(field);
 expect(verifiedWalkJudgeV1(storedOf("valid"),{...liveKey,laneDigest:"sha256:"+"1".repeat(64)} as never)).toEqual({status:"miss",reason:"laneDigest"});
});

for(const row of fixture.coverage.cases)test("coverage: "+row.name,async()=>{
 const coverage={roots:fixture.coverage.roots,excluded:fixture.coverage.excluded};
 expect(await verifiedWalkUncoveredV1(row.rows as unknown as [string,boolean][],coverage,async()=>{})).toBe(row.uncovered);
 expect(oracle.coverage[row.name]).toBe(row.uncovered);
});

test("coverage: progress every batch and cancellation stops the scan",async()=>{
 const rows:[string,boolean][]=Array.from({length:protocol.checkEvery*2+5},(_,index)=>["🧰️framework/p"+index,false]);
 const seen:number[]=[];
 expect(await verifiedWalkUncoveredV1(rows,{roots:["🧰️framework"],excluded:[]},async count=>{seen.push(count);})).toBe(0);
 expect(seen).toEqual([protocol.checkEvery,protocol.checkEvery*2]);
 await expect(verifiedWalkUncoveredV1(rows,{roots:[],excluded:[]},async()=>{throw new Error("cancelled");})).rejects.toThrow("cancelled");
});

test("a walk is recorded only when it retained what it read and all of it is pinned",async()=>{
 const key=base.key,receipts=base.result.receipts,coverage={roots:["🧰️framework"],excluded:["node_modules"]},step=async()=>{};
 const pinned=await verifiedWalkRecordOfV1(key,{sha256:base.result.sha256,receipts,observed:()=>({paths:[{path:".",list:[]},{path:"🧰️framework/a"}],texts:[{path:"package.json"}]})},base.result.bindings,coverage,step);
 expect("record" in pinned&&pinned.record.result.counts).toEqual({scopes:2,receipts:2,paths:2,texts:1});
 expect("record" in pinned&&verifiedWalkParseV1(Buffer.from(JSON.stringify(pinned.record)))).toEqual("record" in pinned?pinned.record:undefined);
 expect(await verifiedWalkRecordOfV1(key,{sha256:base.result.sha256,receipts,observed:()=>({paths:[{path:"🧰️framework/a/node_modules"}],texts:[]})},base.result.bindings,coverage,step)).toEqual({uncovered:1});
 expect(await verifiedWalkRecordOfV1(key,{sha256:base.result.sha256,receipts},base.result.bindings,coverage,step)).toEqual({uncovered:null});
});

test("the record is written atomically, replaced whole and read back; damage reads as corrupt",()=>{
 const directory=join(scratch(),protocol.directory),file=verifiedWalkFileV1(directory,"/state/s/main"),first=verifiedWalkSealV1(structuredClone({version:1,purpose:"verified-dependency-walk",key:base.key,result:base.result}) as never),second=verifiedWalkSealV1({...first,result:{...first.result,counts:{...first.result.counts,paths:1}}} as never);
 expect(verifiedWalkReadV1(file)).toBeUndefined();
 verifiedWalkWriteV1(file,first);expect(verifiedWalkParseV1(verifiedWalkReadV1(file)!)).toEqual(first);
 verifiedWalkWriteV1(file,second);expect(verifiedWalkParseV1(verifiedWalkReadV1(file)!)).toEqual(second);
 expect(readdirSync(directory)).toEqual([file.slice(directory.length+1)]);
 expect(file.slice(directory.length+1)).toMatch(/^[a-f0-9]{16}\.json$/u);
 const folder=join(directory,"folder.json");mkdirSync(folder);
 expect(verifiedWalkJudgeV1(verifiedWalkReadV1(folder),liveKey as never)).toEqual({status:"miss",reason:"corrupt"});
 expect(()=>verifiedWalkWriteV1(join(file,"x"),first as VerifiedWalkRecordV1)).toThrow();
 expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
});

for(const row of fixture.lane.cases)test("lane: "+row.name,()=>{
 const home=scratch(),live=join(home,"live"),lane=join(home,"lane"),other=join(home,"other");
 for(const folder of [live,lane,other])mkdirSync(folder);
 const digest="sha256:"+"a".repeat(64),receipt={digest,consistent:row.consistent,liveRoot:live,snapshotRoot:lane,...(row.generation===undefined?{}:{generation:row.generation})};
 const marker=row.marker==="match"?digest:row.marker==="other"?"sha256:"+"b".repeat(64):undefined,workspace=row.workspace==="lane"?lane:row.workspace==="live"?live:other;
 expect(snapshotLaneIdentityV1(receipt,marker,workspace)).toEqual(row.expect==="identity"?{digest,generation:String(row.generation??"none"),root:realpathSync(lane),liveRoot:live}:undefined);
});

test("every reason has an English and a German line that carries its value",()=>{
 const reasons=Object.keys(texts.en) as VerifiedWalkReasonV1[];
 expect(Object.keys(texts.de)).toEqual(reasons);
 for(const reason of reasons)for(const language of ["en","de"] as const){const line=verifiedWalkLineV1(reason,language,"VALUE");expect(line.length).toBeGreaterThan(8);expect(line.includes("{value}")).toBe(false);}
});
