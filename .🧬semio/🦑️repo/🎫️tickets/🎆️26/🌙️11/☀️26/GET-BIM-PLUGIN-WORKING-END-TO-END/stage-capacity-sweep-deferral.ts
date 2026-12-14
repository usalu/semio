import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "host-sampling-consumer-recovery");
const target = join(generated, "host-sampling-and-sweep-deferral");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
function patch(body: string, anchor: string, revised: string) {
    if (body.split(anchor).length !== 2) throw Error("Unexpected anchor " + anchor);
    return body.replace(anchor, () => revised);
}
const rows: [string, string, string, string][] = JSON.parse(verified(join(source, "updates.json"), "a3041e2268eb2c94abd2a680d5933150c22850a3a2f20e0da62d1bcab51e082b"));
if (existsSync(target)) throw Error("Stage already exists");
const sources = new Map(rows.map(([path, live, pre, post]) => {
    verified(path, live);
    return [path, {live, pre, body: verified(join(source, "tree", path), post)}] as const;
}));
const shardPath = rows.find(([path]) => path.endsWith("/🛰️shard/🟦️.ts"))?.[0];
const testPath = rows.find(([path]) => path.endsWith("/🔁️continuous/🟦️.ts"))?.[0];
if (!shardPath || !testPath) throw Error("Expected guarded shard and tests");
const shard = sources.get(shardPath)!;
shard.body = patch(shard.body, "at least one; unknown free memory means one.", "with zero when availability cannot safely fund a compiler job.");
shard.body = patch(shard.body,
    " if(availableMegabytes===undefined)return 1;\n return Math.max(1,Math.min(memory.jobsMaximum,Math.floor(Math.min(memory.capMegabytes,availableMegabytes-memory.reserveMegabytes)/memory.ceilingMegabytes)));",
    " if(availableMegabytes===undefined||!Number.isFinite(availableMegabytes))return 0;\n return Math.max(0,Math.min(memory.jobsMaximum,Math.floor(Math.min(memory.capMegabytes,availableMegabytes-memory.reserveMegabytes)/memory.ceilingMegabytes)));");

const sweepPath = shardPath.replace("/🛰️shard/🟦️.ts", "/🏃️sweep/🟦️.ts");
const sweepHash = "22e514c45ed9ff742a7f124c98ec6a75073c00cbb490742f90c72d30e8efa1f4";
let sweep = verified(sweepPath, sweepHash);
const calculation = " const available=peers.find(peer=>peer.origin===request.origin)?.availableMegabytes??self.freeMegabytes,jobs=brokenJobsV1(available,limits);\n";
sweep = patch(sweep, calculation, "");
sweep = patch(sweep,
    " const ready=Object.keys(dirty).filter(key=>forced||began-dirty[key]!>=limits.sweep.quietSeconds*1000),share=brokenShareV1(ready,dirty,request.origin,peers,began,limits),waiting=Object.keys(dirty).length-share.mine.length;\n const picked=share.mine,workspace=",
    calculation + " const ready=Object.keys(dirty).filter(key=>forced||began-dirty[key]!>=limits.sweep.quietSeconds*1000);\n const picked=jobs===0?[]:brokenShareV1(ready,dirty,request.origin,peers,began,limits).mine;\n const waiting=Object.keys(dirty).length-picked.length,workspace=");
sources.set(sweepPath, {live: sweepHash, pre: sweepHash, body: sweep});

const oraclePath = testPath.replace("/🟦️.ts", "/🐍️oracle.py");
const oracleHash = "67c1f00361203c5b9e8d312ca26f2e69987e14f35aff9f98e4c4850de46d8d43";
const oracle = patch(verified(oraclePath, oracleHash),
    "    if available is None: return 1\n    return max(1,min(maximum,int(min(cap,available-reserve)//ceiling)))",
    "    if available is None: return 0\n    return max(0,min(maximum,int(min(cap,available-reserve)//ceiling)))");
sources.set(oraclePath, {live: oracleHash, pre: oracleHash, body: oracle});

const test = sources.get(testPath)!;
const marker = 'test("sweep: the Rust check runs with the test targets';
test.body = patch(test.body, marker, [
    'test("sweep defers cold checks without enough measured memory and replays the retained work",scratch(async directory=>{',
    ' const h=await harness(directory);let snapshots=0;',
    ' for(const freeMegabytes of [undefined,0,policy.check.memory.reserveMegabytes+policy.check.memory.ceilingMegabytes-1]){',
    '  const self={origin:"g1-m01",load:0,cores:8,...freeMegabytes===undefined?{}:{freeMegabytes}};',
    '  const idle=await brokenSweepOnceV1(request(h),{...h.base,self,peers:()=>[],boards:()=>[],snapshot:async path=>{snapshots++;return {root:path,digest:""};},...journalOf([{path:"seed.rs",atMs:1}])});',
    '  expect(idle.mode).toBe("idle");expect(idle.deferred).toBeGreaterThan(0);expect(idle.board.dirty["(workspace)"]).toBeDefined();',
    ' }',
    ' expect(snapshots).toBe(0);expect(h.calls).toEqual([]);expect(h.typechecks).toEqual([]);',
    ' await brokenSweepOnceV1(request(h),{...h.base,peers:()=>[],boards:()=>[],...journalOf([])});',
    ' expect(h.calls).toHaveLength(1);',
    '}));',
    '',
    marker,
].join("\n"));

const staging = mkdtempSync(target + "-"), updates = [];
for (const [path, {live, pre, body}] of sources.entries()) {
    const out = join(staging, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
    updates.push([path, live, pre, hash(body)]);
}
const normalized = JSON.stringify(updates) + "\n";
writeFileSync(join(staging, "updates.json"), normalized);
renameSync(staging, target);
console.log(JSON.stringify({manifest: hash(normalized), paths: updates.length}));
