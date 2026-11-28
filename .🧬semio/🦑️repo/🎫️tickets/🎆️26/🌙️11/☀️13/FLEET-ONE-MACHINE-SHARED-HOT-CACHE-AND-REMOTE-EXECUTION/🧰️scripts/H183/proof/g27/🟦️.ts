import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {cargoRequestIdentityV1} from "../g26/🟦️.ts";
import {cargoTimingLedgerRowV1} from "../g16/🟦️.ts";
import corpus from "./🔣️.json";

const here=fileURLToPath(new URL(".",import.meta.url));
const python=(()=>{for(const name of ["python3","python"]){const run=spawnSync(name,["--version"]);if(run.status===0)return name;}return undefined;})();
const identities=corpus.requests.map(request=>cargoRequestIdentityV1(request));

test("the shape of every request equals the independent Python oracle",()=>{
 if(python===undefined)return;
 const run=spawnSync(python,["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"../g28/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(identities.map(row=>JSON.parse(JSON.stringify(row.shape)))).toEqual(JSON.parse(run.stdout));
});

for(const row of corpus.relations)test(`requests ${row.a} and ${row.b} are ${row.relation}`,()=>{
 const a=identities[row.a]!,b=identities[row.b]!;
 if(row.relation==="same-build")expect(a.buildKey).toBe(b.buildKey);
 if(row.relation==="different-build")expect(a.buildKey).not.toBe(b.buildKey);
 if(row.relation==="same-request")expect(a.requestKey).toBe(b.requestKey);
 if(row.relation==="different-request")expect(a.requestKey).not.toBe(b.requestKey);
});

test("a test request that differs only in the filter builds once and passes the filter at run time",()=>{
 const plain=identities[0]!,filtered=identities[1]!;
 expect(filtered.buildKey).toBe(plain.buildKey);
 expect(filtered.shape.builds).toEqual(plain.shape.builds);
 expect(filtered.shape.runs).toEqual(["filter=law_x"]);
 expect(identities[2]!.shape.runs).toEqual(["arg=law_x","arg=--exact"]);
});

test("a ledger row names the build and the request of its launch so equal requests can be counted",()=>{
 const row=JSON.parse(cargoTimingLedgerRowV1(1,"cargo:test","store","begin",1,0,identities[1]));
 expect(row.build).toBe(identities[0]!.buildKey.slice(0,16));
 expect(row.request).toBe(identities[1]!.requestKey.slice(0,16));
 expect(row.request).not.toBe(identities[0]!.requestKey.slice(0,16));
 expect(JSON.parse(cargoTimingLedgerRowV1(1,"cargo:test","store","begin",1,0)).build).toBeUndefined();
});
