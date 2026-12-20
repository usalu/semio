/** 🪞️ Contract: the summary, relation, comparison, finding and repair vectors of the shared fixture hold in the `.mjs` twin and in the Python oracle, the fixture and the records validate against their closed schemas, the policy agrees with the attest authority and the healer, and the store readers return only closed records of their own origin.
 * @see ../🟨️.mjs @see ../🧬️schema/🔣️.json */
import Ajv from "ajv";
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import attest from "../../../🩺️attest/🧬️schema/🔣️.json" with {type:"json"};
import {HEADS_POLICY_V1,headsBucketV1,headsCompareV1,headsFileV1,headsFindingsV1,headsFnv32V1,headsHealVerdictV1,headsNoticeV1,headsReadAllV1,headsRecordValidV1,headsRelationV1,headsResolveV1,headsSummaryV1,type HeadsRecordV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const record=(originId:string,cursors:object,rows:{path:string;hlc:string}[],limit:number,wallMs=1):HeadsRecordV1=>({version:1,originId,wallMs,cursors,...headsSummaryV1(rows,limit)} as HeadsRecordV1);

test("the fixture is closed against its schema",()=>{
 const check=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Fixture"});
 expect(check(fixture)).toBe(true);
 expect(check.errors).toBeNull();
});

for(const row of fixture.hashes)test(`fnv vector ${JSON.stringify(row.text)}`,()=>{
 expect(headsFnv32V1(row.text)).toBe(row.fnv32);
 expect(headsBucketV1(row.text)).toBe(row.bucket);
});
for(const row of fixture.summaries)test(`summary vector: ${row.name}`,()=>{expect<unknown>(headsSummaryV1(row.rows,row.limit)).toEqual(row.expected);});
for(const row of fixture.relations)test(`relation vector: ${row.name}`,()=>{expect<string>(headsRelationV1(row.left as Parameters<typeof headsRelationV1>[0],row.right as Parameters<typeof headsRelationV1>[1])).toBe(row.expected);});
for(const row of fixture.compares)test(`compare vector: ${row.name}`,()=>{
 const one=record(row.reference.originId,row.reference.cursors,row.reference.rows,row.limit),two=record(row.other.originId,row.other.cursors,row.other.rows,row.limit);
 expect<unknown>(headsCompareV1(one,two)).toEqual(row.expected);
});
for(const row of fixture.findings)test(`findings vector: ${row.name}`,()=>{
 const records=row.records.map(item=>record(item.originId,item.cursors,item.rows,row.limit,row.nowMs-item.ageMs));
 expect<unknown>(headsFindingsV1(records,row.nowMs)).toEqual(row.expected);
});
for(const row of fixture.heals)test(`heal vector: ${row.name}`,()=>{expect<string>(headsHealVerdictV1(row.input as Parameters<typeof headsHealVerdictV1>[0])).toBe(row.expected);});

test("every verdict of the schema is exercised by the vectors",()=>{
 const seen=new Set(fixture.heals.map(row=>row.expected));
 for(const verdict of schema.definitions.HealVerdict.enum)expect(seen.has(verdict)).toBe(true);
 const compared=new Set(fixture.compares.map(row=>row.expected.verdict)),relations=new Set(fixture.compares.map(row=>row.expected.relation));
 for(const verdict of schema.definitions.Verdict.enum)expect(compared.has(verdict)).toBe(true);
 for(const relation of schema.definitions.Relation.enum)expect(relations.has(relation)).toBe(true);
});

test("a record the summary produces is closed against the Heads record of the attest schema, a damaged one is not",()=>{
 const check=new Ajv({strict:false}).compile({...attest,$ref:"#/definitions/Heads"});
 const good=record("g1-m02",fixture.compares[0]!.reference.cursors,fixture.compares[0]!.reference.rows,HEADS_POLICY_V1.sampleLimit);
 expect(check(good)).toBe(true);
 expect(headsRecordValidV1(good,"g1-m02")).toBe(true);
 expect(headsRecordValidV1(good,"g1-m03")).toBe(false);
 for(const bad of [{...good,extra:1},{...good,root:"0".repeat(16)},{...good,buckets:"zz"},{...good,floor:"nope"},{...good,sample:[{path:"",hlc:good.floor}]},{...good,version:2}]){
  expect(headsRecordValidV1(bad,"g1-m02")).toBe(false);
 }
 expect(check({...good,extra:1})).toBe(false);
 expect(check({...good,root:"xyz"})).toBe(false);
});

test("the policy agrees with the attest authority, bounds the record and the sample of a full manifest fits the byte bound",()=>{
 expect([...HEADS_POLICY_V1.authorityOrigins]).toEqual((attest.definitions.HeadAuthority as {const:{origins:string[]}}).const.origins);
 expect(HEADS_POLICY_V1.sampleLimit).toBe((attest.definitions.Heads.properties.sample as {maxItems:number}).maxItems);
 expect(HEADS_POLICY_V1.maximumPathBytes).toBe((attest.definitions.Heads.properties.sample.items.properties.path as {maxLength:number}).maxLength);
 expect(HEADS_POLICY_V1.bucketCount*HEADS_POLICY_V1.bucketHexWidth).toBe(2048);
 const rows=Array.from({length:3000},(_,index)=>({path:`${"d/".repeat(120)}f${index}.ts`,hlc:`17975640000${String(index%100).padStart(2,"0")}-000000-g1-m01`}));
 const worst=record("g1-m01",{"g1-m01":{segment:1,bytes:1}},rows,HEADS_POLICY_V1.sampleLimit);
 expect(worst.sample).toHaveLength(HEADS_POLICY_V1.sampleLimit);
 expect(Buffer.byteLength(JSON.stringify(worst))).toBeLessThan(HEADS_POLICY_V1.maximumBytes);
});

test("a typed notice fills both languages and keeps an unknown placeholder",()=>{
 const notice=headsNoticeV1("heads.republish",{worker:"g1-m02",path:"a/b",other:"aa",reference:"bb",attempt:2});
 expect(notice.en).toContain("g1-m02");expect(notice.de).toContain("g1-m02");
 expect(notice.en).toContain("attempt 2");expect(notice.de).toContain("Versuch 2");
 expect(headsNoticeV1("heads.skipped",{worker:"w"}).en).toContain("{path}");
});

test("the store readers return closed records of their own origin and resolve heads through the journals",()=>{
 const store=mkdtempSync(join(tmpdir(),"heads-store-"));scratch.push(store);
 const good=record("g1-m02",{"g1-m01":{segment:1,bytes:1}},[{path:"a.ts",hlc:"1797564000000-000000-g1-m01"}],8);
 for(const [origin,value] of [["g1-m02",good],["g1-m03",good],["g1-m04","{broken"]] as const){
  mkdirSync(join(store,"v1","origins",origin),{recursive:true});
  writeFileSync(headsFileV1(store,origin),typeof value==="string"?value:JSON.stringify(value));
 }
 expect(headsReadAllV1(store).map(item=>item.originId)).toEqual(["g1-m02"]);
 expect(headsReadAllV1(join(store,"missing"))).toEqual([]);
 const directory=join(store,"v1","origins","g1-m01","segments");mkdirSync(directory,{recursive:true});
 const sha="a".repeat(64),base="b".repeat(64);
 writeFileSync(join(directory,"000000000001.jsonl"),[JSON.stringify({version:1,hlc:"1797564000000-000000-g1-m01",operation:"put",path:"a.ts",sha256:sha,base}),JSON.stringify({version:1,hlc:"1797564000001-000000-g1-m01",operation:"delete",path:"b.ts"})].join("\n")+"\n");
 const found=headsResolveV1(store,[{path:"a.ts",hlc:"1797564000000-000000-g1-m01"},{path:"b.ts",hlc:"1797564000001-000000-g1-m01"},{path:"c.ts",hlc:"1797564000002-000000-g1-m09"}]);
 expect([...found]).toEqual([["a.ts\u00001797564000000-000000-g1-m01",{sha256:sha,base,origin:"g1-m01"}]]);
});

test("the Python oracle agrees with the fixture",()=>{
 const run=spawnSync("python3",["-E",join(here,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(run.stdout).toContain("0 mismatches");
 expect(run.status).toBe(0);
});
