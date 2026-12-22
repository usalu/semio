/** 🪜️ Contract: a worker whose fresh attestation shows its replica behind the cut of a request is tried after those that cover it (never excluded), one whose position is unknown (no, stale or cut-less attestation) in between; the verdicts equal an independent Python reading on a grid of cuts and attestations; the sentences exist in English and German.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import rules from "../🔣️.json" with {type:"json"};
import {checkoutPeerLagV1,orderPeersByLagV1,type PeerReplicaV1} from "../🟦️.ts";

const here=join(dirname(fileURLToPath(import.meta.url)),"..");
const NOW=1_800_000_000_000;
const need={"g1-m02":{segment:121,bytes:83537},"g1-server":{segment:1489,bytes:1118600}};
const peers:(PeerReplicaV1|undefined)[]=[undefined,{wallMs:NOW-5000},
 ...[0,rules.maximumAttestationAgeSeconds*1000,rules.maximumAttestationAgeSeconds*1000+1000].flatMap(age=>[
  {wallMs:NOW-age,cursors:{...need}},
  {wallMs:NOW-age,cursors:{...need,"g1-server":{segment:1489,bytes:1106422}}},
  {wallMs:NOW-age,cursors:{...need,"g1-server":{segment:1488,bytes:9999999}}},
  {wallMs:NOW-age,cursors:{...need,"g1-server":{segment:1490,bytes:0}}},
  {wallMs:NOW-age,cursors:{"g1-server":need["g1-server"]}},
  {wallMs:NOW-age,cursors:{}},
 ])];
const needs=[undefined,need,{},{"g1-m02":{segment:121,bytes:83538}}];

test("the lag verdict equals an independent Python reading on a grid of cuts and attestations",()=>{
 const rows=needs.flatMap(n=>peers.map(p=>({need:n??null,peer:p??null,nowMs:NOW})));
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json")],{input:JSON.stringify({decide:rows}),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout).decide as {verdict:string;reason:string;behind:string[]}[];
 needs.forEach((n,i)=>peers.forEach((p,j)=>{
  const got=checkoutPeerLagV1("g1-m15",n,p,NOW),want=expected[i*peers.length+j]!;
  expect({verdict:got.verdict,reason:got.reason,behind:[...got.behind]},JSON.stringify({n,p})).toEqual(want);
 }));
 expect(new Set(expected.map(row=>row.reason))).toEqual(new Set(["unneeded","none","stale","behind","covers"]));
});

test("the order puts covering workers first, unknown ones next, lagging ones last and keeps the given order inside a group",()=>{
 const lag=new Map([["a","behind"],["b","covers"],["c","unknown"],["d","behind"],["e","covers"],["f","unknown"]].map(([origin,verdict])=>[origin!,{verdict,reason:verdict,behind:[],ageSeconds:0,en:"",de:""} as never]));
 const items=["a","b","c","d","e","f","z"].map(origin=>({origin}));
 const ours=orderPeersByLagV1(items,lag).map(row=>row.origin);
 expect(ours).toEqual(["b","e","c","f","z","a","d"]);
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json")],{input:JSON.stringify({order:[{items:items.map(row=>({origin:row.origin,verdict:lag.get(row.origin)?.verdict??"unknown"}))}]}),encoding:"utf8"});
 expect(JSON.parse(run.stdout).order[0]).toEqual(ours);
 expect(orderPeersByLagV1(items,new Map()).map(row=>row.origin)).toEqual(items.map(row=>row.origin));
});

test("the measured case of 12-20: g1-m15 at 1106422 bytes of the server stream behind a requester at 1118600 is behind; g1-m14 at the same cut is not",()=>{
 const m15=checkoutPeerLagV1("g1-m15",need,{wallMs:NOW-35_000,cursors:{...need,"g1-server":{segment:1489,bytes:1106422}}},NOW);
 expect(m15).toMatchObject({verdict:"behind",behind:["g1-server"],ageSeconds:35});
 expect(m15.en).toBe("g1-m15: its replica is behind this machine in g1-server 1489:1118600 > 1489:1106422 (35 s old); it would hold the job for up to 8 s and then refuse it with replica-behind");
 expect(m15.de).toBe("g1-m15: sein Replikat liegt hinter dieser Maschine in g1-server 1489:1118600 > 1489:1106422 (35 s alt); er würde die Arbeit bis zu 8 s festhalten und sie dann mit replica-behind ablehnen");
 expect(checkoutPeerLagV1("g1-m14",need,{wallMs:NOW-54_000,cursors:{...need}},NOW).verdict).toBe("covers");
});

test("every sentence exists in English and German with the same keys and the same placeholders",()=>{
 expect(Object.keys(rules.messages.en).sort()).toEqual(Object.keys(rules.messages.de).sort());
 for(const key of Object.keys(rules.messages.en)){
  const holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(row=>row[1]!).sort();
  expect(holes((rules.messages.de as Record<string,string>)[key]!),key).toEqual(holes((rules.messages.en as Record<string,string>)[key]!));
 }
});
