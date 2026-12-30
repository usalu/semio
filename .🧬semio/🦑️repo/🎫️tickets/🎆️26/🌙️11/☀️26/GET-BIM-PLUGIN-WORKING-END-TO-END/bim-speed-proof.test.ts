import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { bimSpeedProofV1, checkBimSpeedReportV1, measured, speedCanMissV1, verifyBimSpeedProofV1 } from "./bim-speed-proof.ts";
import vectors from "./bim-speed-proof-vectors.json";
const cases: Record<string, [number, number]> = { "hover.plan": [24,16], "hover.world": [24,16], "wallPreview.plan": [8,16], "drag.plan": [8,16], "commitWall.plan": [10,100], "commitWall.world": [10,100], "commitDrag.plan": [1,100], "commitDrag.world": [1,100], "changeProperty.plan": [8,100], "changeProperty.world": [8,100], "undo.plan": [4,100], "undo.world": [4,100], "switchStorey.plan": [8,100], "switchStorey.world": [8,100], "switchStorey.section": [8,100] };
const row = (n: number, target: number) => ({ count: n, withoutVisibleChange: 0, blankFrames: 0, targetMs: target, p95Ms: target, met: true, observationsMs: Array(n).fill(target) });
const report = (model: string) => ({ model, samples: 8, failures: [] as string[], skipped: [] as string[], open: { plan: 1, world: 1 }, actions: { ...Object.fromEntries(Object.entries(cases).map(([k,[n,t]]) => [k,row(n,t)])), "openSchedule.schedule": { count: 1, p95Ms: 1 } }, frames: Object.fromEntries(["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"].map(k => [k,row(3,16.7)])) });
const identity = { candidateSha256: "a".repeat(64), releaseSha256: "b".repeat(64), componentSha256: "c".repeat(64), sourceCut: "d".repeat(64), provenanceSha256: "e".repeat(64), suiteSha256: "1".repeat(64) };
const hash = (x: string) => createHash("sha256").update(x).digest("hex");
test("complete profiles reject gaps, misleading verdicts and precise threshold misses", () => {
  for (const model of ["house", "office", "empty"]) checkBimSpeedReportV1(report(model), model);
  for (const mutation of [(x:any)=>delete x.actions["drag.plan"],(x:any)=>x.failures.push("failed"),(x:any)=>x.actions["drag.plan"].blankFrames++, (x:any)=>x.frames.panPlan.observationsMs[0]=100, (x:any)=>x.actions["drag.plan"].observationsMs[0]=16.04]) { const x=report("house"); mutation(x); expect(()=>checkBimSpeedReportV1(x,"house")).toThrow(); }
  const empty = report("empty");
  empty.actions["hover.plan"].observationsMs.fill(60);
  expect(() => checkBimSpeedReportV1(empty, "empty")).toThrow("Missed action hover.plan");
  for (const vector of vectors.cases) { const sorted=[...vector.samples].sort((a,b)=>a-b); const p=sorted[Math.ceil(sorted.length*.95)-1]!; expect(measured({ count: sorted.length, observationsMs: vector.samples, p95Ms: Math.round(p*10)/10, met: p<=vector.target }, vector.target)).toBe(vector.pass); }
});
test("an empty model may miss only an unhit hover and unavailable storey or schedule", () => {
  for (const vector of vectors.missing) {
    expect(speedCanMissV1(vector.model, vector.action)).toBe(vector.allowed);
    const sample = report(vector.model);
    const [count, target] = cases[vector.action]!;
    sample.actions[vector.action] = { ...row(0, target), withoutVisibleChange: count, p95Ms: null, met: null } as any;
    if (vector.allowed) expect(() => checkBimSpeedReportV1(sample, vector.model)).not.toThrow();
    else expect(() => checkBimSpeedReportV1(sample, vector.model)).toThrow("Missed action " + vector.action);
  }
  for (const [action, [count, target]] of Object.entries(cases)) {
    if (speedCanMissV1("empty", action)) continue;
    for (const visible of [0, count - 1]) {
      const sample = report("empty");
      sample.actions[action] = { ...row(visible, target), withoutVisibleChange: count - visible, p95Ms: visible ? target : null, met: visible ? true : null } as any;
      expect(() => checkBimSpeedReportV1(sample, "empty")).toThrow("Missed action " + action);
    }
  }
  const empty = report("empty");
  empty.skipped.push("schedule: no schedule offers Show", "switchStorey: the plan never changed");
  expect(() => checkBimSpeedReportV1(empty, "empty")).not.toThrow();
  empty.skipped.push("commitWall: the plan never changed");
  expect(() => checkBimSpeedReportV1(empty, "empty")).toThrow("Failed or skipped speed operation");
});
test("proof checks identity, canonical bytes and every report hash", async () => {
  const root=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated"); await mkdir(root,{recursive:true}); const dir=await mkdtemp(join(root,"speed-proof-"));
  try { const hashes: Record<string,string>={}; for(const model of ["house","office","empty"]) {const text=JSON.stringify(report(model)); hashes[model]=hash(text); await writeFile(join(dir,model+".json"),text); } const bytes=Buffer.from(JSON.stringify(bimSpeedProofV1(identity,hashes),null,2)+"\n"); await verifyBimSpeedProofV1(bytes,identity,dir); await expect(verifyBimSpeedProofV1(bytes,{...identity, sourceCut:"f".repeat(64)},dir)).rejects.toThrow(); await expect(verifyBimSpeedProofV1(bytes,{...identity, suiteSha256:"2".repeat(64)},dir)).rejects.toThrow("Speed proof identity differs: suiteSha256"); await expect(verifyBimSpeedProofV1(Buffer.from(bytes.toString()+" "),identity,dir)).rejects.toThrow(); await writeFile(join(dir,"house.json"),"{}"); await expect(verifyBimSpeedProofV1(bytes,identity,dir)).rejects.toThrow(); } finally { await rm(dir,{recursive:true,force:true}); }
});
