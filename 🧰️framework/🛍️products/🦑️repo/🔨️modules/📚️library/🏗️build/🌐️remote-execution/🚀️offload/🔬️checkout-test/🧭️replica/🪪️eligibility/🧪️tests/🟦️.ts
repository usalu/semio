/** 🪪️ Contract: gate work goes to a worker whose readiness record is fresh and ready, or that polls live with the very sealed code digest and platform key of the requester; a stale record alone, a stale poll, other code, another toolchain or a missing digest never qualify. The table equals an independent Python reading, and both languages say why.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../🔣️.json" with {type:"json"};
import {checkoutPeerEligibilityV1,checkoutPeerWhyV1,peerPollsFromMachinesV1,type PeerWhyRowV1,type PeerEvidenceV1,type PeerExpectationV1,type PeerReasonV1} from "../🟦️.ts";

const here=join(dirname(fileURLToPath(import.meta.url)),"..");
const mine:PeerExpectationV1={code:"c0aeea5b1a458143",platform:"macos-arm64-312cc5b2932fbb31"};
const grid=():{evidence:PeerEvidenceV1;expect:PeerExpectationV1}[]=>{
 const rows:{evidence:PeerEvidenceV1;expect:PeerExpectationV1}[]=[];
 const records=[undefined,{liveness:"ready",platform:"macos"},{liveness:"silent",platform:"macos"},{liveness:"offline",platform:"macos"},{liveness:"working",platform:"macos"},{liveness:"working",platform:"macos",refusal:"stale-launcher"},{liveness:"ready",platform:"macos",refusal:"stale-launcher"},{liveness:"working",platform:"macos",refusal:"stage-failed"}];
 const polls=[undefined,...[0,policy.maximumPollAgeSeconds,policy.maximumPollAgeSeconds+1].flatMap(ageSeconds=>[{code:mine.code,platform:mine.platform},{code:"fefdaabb1a64af6a",platform:mine.platform},{code:mine.code,platform:"macos-arm64-0000000000000000"},{code:null,platform:mine.platform},{code:mine.code,platform:null}].map(row=>({ageSeconds,...row})))];
 for(const record of records)for(const poll of polls)for(const own of [mine,{code:null,platform:mine.platform},{code:mine.code,platform:null}])rows.push({evidence:{origin:"g1-m14",...record===undefined?{}:{record},...poll===undefined?{}:{poll}},expect:own});
 return rows;
};

test("the eligibility table equals an independent Python reading on a grid of records, polls and expectations",()=>{
 const rows=grid();
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json")],{input:JSON.stringify(rows.map(row=>({record:row.evidence.record??null,poll:row.evidence.poll??null,expect:row.expect}))),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {reason:PeerReasonV1;eligible:boolean}[];
 rows.forEach((row,index)=>{const got=checkoutPeerEligibilityV1(row.evidence,row.expect);expect({reason:got.reason,eligible:got.eligible},JSON.stringify(row)).toEqual(expected[index]);});
 expect(new Set(expected.map(row=>row.reason))).toEqual(new Set(["record","poll","record-stale","poll-stale","code-differs","code-unknown","platform-differs","no-evidence","launcher-refused"]));
});

test("the rule: a stale record alone never qualifies, a live poll with current code does, even when the record is stale",()=>{
 expect(checkoutPeerEligibilityV1({origin:"a",record:{liveness:"offline",platform:"macos"}},mine).eligible).toBe(false);
 expect(checkoutPeerEligibilityV1({origin:"a",record:{liveness:"silent",platform:"macos"},poll:{ageSeconds:3,...mine}},mine)).toMatchObject({eligible:true,reason:"poll"});
 expect(checkoutPeerEligibilityV1({origin:"a",record:{liveness:"ready",platform:"macos"},poll:{ageSeconds:900,code:"x",platform:"y"}},mine)).toMatchObject({eligible:true,reason:"record"});
 expect(checkoutPeerEligibilityV1({origin:"a",poll:{ageSeconds:3,code:"x",platform:mine.platform}},mine)).toMatchObject({eligible:false,reason:"code-differs"});
});

test("the rule: a worker whose record publishes a stale launcher gets no gate work however current its poll is, another refusal does not block it",()=>{
 const poll={ageSeconds:3,...mine};
 expect(checkoutPeerEligibilityV1({origin:"g1-m11",record:{liveness:"working",platform:"macos",refusal:"stale-launcher"},poll},mine)).toMatchObject({eligible:false,reason:"launcher-refused"});
 expect(checkoutPeerEligibilityV1({origin:"g1-m11",record:{liveness:"working",platform:"macos",refusal:"stage-failed"},poll},mine)).toMatchObject({eligible:true,reason:"poll"});
 const said=checkoutPeerEligibilityV1({origin:"g1-m11",record:{liveness:"working",platform:"macos",refusal:"stale-launcher"}},mine);
 expect(said.en).toBe("g1-m11: its readiness record refuses gate work (stale-launcher) until the launcher of that machine is rebuilt, whatever it polls");
 expect(said.de).toContain("stale-launcher");
});

test("every reason is said in English and German with its numbers",()=>{
 const stale=checkoutPeerEligibilityV1({origin:"g1-m14",record:{liveness:"offline",platform:"macos"},poll:{ageSeconds:95,...mine}},mine);
 expect(stale.en).toBe("g1-m14: its last poll is 95 s old, more than 30 s, and its readiness record is not ready (offline)");
 expect(stale.de).toBe("g1-m14: seine letzte Abfrage ist 95 s alt, mehr als 30 s, und sein Bereitschaftsdatensatz ist nicht bereit (offline)");
 for(const language of ["en","de"] as const)for(const [reason,template] of Object.entries(policy.messages[language]))expect(template.length>0&&template.startsWith("{origin}:"),reason).toBe(true);
 expect(Object.keys(policy.messages.en).sort()).toEqual(Object.keys(policy.messages.de).sort());
});

test("the polls come out of the rows of the scheduler load table, the own expectation from the own row, and a machine without a digest carries none",()=>{
 const read=peerPollsFromMachinesV1([{origin:"me",platform:{key:"k1"},ageSeconds:1,code:"aa"},{origin:"g1-m07",platform:{key:"k1"},ageSeconds:4,code:"aa"},{origin:"g1-m10",platform:{key:"k1"},ageSeconds:2}],"me");
 expect(read.own).toEqual({code:"aa",platform:"k1"});
 expect(read.polls.get("g1-m07")).toEqual({ageSeconds:4,code:"aa",platform:"k1"});
 expect(read.polls.get("g1-m10")).toEqual({ageSeconds:2,code:null,platform:"k1"});
 expect(peerPollsFromMachinesV1([],"me").own).toEqual({code:null,platform:null});
});

test("the reasons a request names for the workers it could not use equal the vectors and an independent Python reading",()=>{
 const vectors=JSON.parse(readFileSync(join(here,"🧪️why.json"),"utf8")) as {id:string;rows:PeerWhyRowV1[];en:string;de:string}[];
 const run=spawnSync("python3",["-I",join(here,"🐍️why.py"),join(here,"🔣️.json")],{input:JSON.stringify(vectors.map(vector=>vector.rows)),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {en:string;de:string}[];
 vectors.forEach((vector,index)=>{
  expect(checkoutPeerWhyV1(vector.rows,"en"),vector.id).toBe(vector.en);
  expect(checkoutPeerWhyV1(vector.rows,"de"),vector.id).toBe(vector.de);
  expect(oracle[index],vector.id).toEqual({en:vector.en,de:vector.de});
 });
 expect(Object.keys(policy.why.en).sort()).toEqual(Object.keys(policy.why.de).sort());
});
