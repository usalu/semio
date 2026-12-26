/** 💽️ Contract: a persisted half is adopted only when every check passes, a sealed plan only when its digest holds and names the asked source and registry, and the closure of a target reaches exactly the owners of its edges; the digests equal an independent Python oracle, the stored shapes validate against the schema.
 * @see ../🟨️.mjs
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,truncateSync,writeFileSync,readdirSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {gunzipSync} from "fflate";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import * as persist from "../🟨️.mjs";

const roots:string[]=[],lab=()=>{const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"persist-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const oracle=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"}).stdout);
const ajv=new Ajv({strict:false}),record=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/HalfRecord"} as never),file=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/RecordFile"} as never),seal=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/PlanSeal"} as never);
const files=(root:string):string[]=>readdirSync(root).flatMap(name=>statSync(join(root,name)).isDirectory()?files(join(root,name)):[join(root,name)]);

test("the digests of rows equal the independent oracle",()=>{
 expect(fixture.rowDigestCases.map(each=>persist.rowDigestV1(each.rows))).toEqual(oracle.rowDigests);
 expect(persist.rowDigestV1(fixture.rows)).toBe(oracle.fixtureRows);
 expect(oracle.rowDigests[0]).not.toBe(oracle.rowDigests[2]);
});

for(const each of fixture.records)test("a persisted half: "+each.name,async()=>{
 const root=lab(),base={root,format:fixture.format,registryDigest:fixture.registryDigest,owner:"@w/o",half:"targets" as const,question:"q"};
 persist.storeHalfV1({...base,facts:{files:["a.ts"]},rows:fixture.rows});
 const [path]=files(root);
 const packed=readFileSync(path),newline=packed.indexOf(10),header=JSON.parse(packed.subarray(0,newline).toString());
 expect(file(header)).toBe(true);
 expect(record(JSON.parse(Buffer.from(gunzipSync(packed.subarray(newline+1))).toString()))).toBe(true);
 if(each.mutate==="row"){packed[packed.length-1]^=1;writeFileSync(path,packed);}
 if(each.mutate==="truncate")truncateSync(path,40);
 if(each.mutate==="delete")rmSync(path);
 const ask={...base,...(each.mutate==="format"?{format:"f2"}:{}),...(each.mutate==="registry"?{registryDigest:"r2"}:{}),...(each.mutate==="question"?{question:"other"}:{})};
 const seen:unknown[]=[],answer=await persist.adoptHalfV1({...ask,holds:rows=>{seen.push(rows);return each.holds;}});
 const expected=each.expect==="hit"?"hit":each.expect;
 if(expected==="hit"){expect(answer.kind).toBe("hit");expect(answer).toMatchObject({facts:{files:["a.ts"]}});}
 else{expect(answer).toMatchObject({kind:"miss",reason:expected});expect((answer as {text:string}).text).toContain(" | ");}
 if(expected!=="hit"&&expected!=="stale")expect(seen).toEqual([]);
});

test("a cancelled check throws before it reads and between its steps",async()=>{
 const root=lab(),base={root,format:"f",registryDigest:"r",owner:"o",half:"inputs" as const,question:"q"},signal=new AbortController(),cause=Object.freeze({cancel:"persist"});
 persist.storeHalfV1({...base,facts:1,rows:[]});
 signal.abort(cause);
 await expect(persist.adoptHalfV1({...base,holds:()=>true,signal:signal.signal})).rejects.toBe(cause);
 const later=new AbortController();
 await expect(persist.adoptHalfV1({...base,holds:()=>{later.abort(cause);return true;},signal:later.signal})).rejects.toBe(cause);
});

for(const each of fixture.seal.cases)test("a sealed plan: "+each.name,()=>{
 const root=lab(),made=persist.sealPlanV1({format:fixture.format,sourceDigest:fixture.seal.sourceDigest,registryDigest:fixture.registryDigest,membershipDigest:fixture.seal.membershipDigest,owners:fixture.seal.owners});
 expect(made.planDigest).toBe(oracle.plan);expect(seal(made)).toBe(true);
 const stored=structuredClone(made);
 if(each.mutate==="owner")stored.owners[0]!.recordSha="9".repeat(64);
 if(each.mutate==="digest")stored.planDigest="0".repeat(64);
 expect(persist.publishSealV1(root,stored)).toBe(true);
 const answer=persist.adoptSealV1({root,format:fixture.format,...each.ask});
 if(each.expect==="hit")expect(answer).toMatchObject({kind:"hit",seal:made});else expect(answer).toMatchObject({kind:"miss",reason:each.expect});
});

test("the first seal of a source wins and a second never replaces it",()=>{
 const root=lab(),input={format:"f",sourceDigest:"s",registryDigest:"r",membershipDigest:"m"},first=persist.sealPlanV1({...input,owners:[{owner:"a",question:"q",recordSha:"1".repeat(64)}]}),second=persist.sealPlanV1({...input,owners:[{owner:"a",question:"q",recordSha:"2".repeat(64)}]});
 expect(persist.publishSealV1(root,first)).toBe(true);expect(persist.publishSealV1(root,second)).toBe(false);
 expect(persist.adoptSealV1({root,format:"f",sourceDigest:"s",registryDigest:"r"})).toMatchObject({kind:"hit",seal:first});
});

/** 🕸️ The reach table of a vector as owners to the owners they reach; the vectors list only the owners that reach something. */
const reachOfV1=(reach:object):Record<string,readonly string[]>=>Object.fromEntries(Object.entries(reach).flatMap(([owner,reached])=>Array.isArray(reached)?[[owner,reached.filter((name):name is string=>typeof name==="string")]]:[]));

/** 🕸️ The answer a vector expects: the owners reached, or the refusal of an unknown owner. */
const closureAnswerV1=(value:string|string[]):string[]|"refused"=>{if(Array.isArray(value))return value;if(value==="refused")return value;throw Error("Closed closure answer required: "+value);};

test("the closure of a target equals the independent oracle, an unknown owner is refused",()=>{
 const answers=fixture.closures.map((each):string[]|"refused"=>{try{return persist.closureOwnersV1(reachOfV1(each.reach),each.roots);}catch(error){expect(String((error as Error).message)).toContain("Unknown canonical build owner");return "refused";}});
 expect(answers).toEqual(oracle.closures);expect(answers).toEqual(fixture.closures.map(each=>closureAnswerV1(each.expect)));
});

test("the builder is the largest ready or execute-only worker, the fallback otherwise, equal to the oracle",()=>{
 const answers=fixture.builders.map(each=>persist.chooseBuilderV1(each.workers));
 expect(answers).toEqual(oracle.builders);expect(answers).toEqual(fixture.builders.map(each=>each.expect));
});

test("a body from the fleet is installed only for the hash, owner and question the seal names",async()=>{
 const root=lab(),base={root,format:"f",registryDigest:"r",owner:"o",half:"inputs" as const,question:"q"},sha=persist.storeHalfV1({...base,facts:{a:1},rows:fixture.rows}),body=persist.readHalfBodyV1(root,"o","q")!;
 expect(body.length).toBeGreaterThan(0);
 const other=lab(),row={owner:"o",question:"q",recordSha:sha};
 expect(persist.installHalfBodyV1(other,{...row,recordSha:"0".repeat(64)},body)).toBe(false);
 expect(persist.installHalfBodyV1(other,{...row,owner:"x"},body)).toBe(false);
 expect(persist.installHalfBodyV1(other,{...row,question:"y"},body)).toBe(false);
 expect(persist.installHalfBodyV1(other,row,body.slice(0,-1))).toBe(false);
 expect(persist.installHalfBodyV1(other,row,body)).toBe(true);
 expect(await persist.adoptHalfV1({...base,root:other,holds:()=>true})).toMatchObject({kind:"hit",facts:{a:1}});
});

test("every verdict text is bilingual",()=>{
 for(const code of Object.keys(schema.definitions.Verdict.const))expect(persist.describeVerdictV1(code,{owner:"o",half:"h",source:"s",owners:1})).toMatch(/ \| /);
});
