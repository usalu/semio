import Ajv from "ajv";
import headroomSchema from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import {readBrokerHeadroomV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts";
import { afterAll, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { OFFLOAD_POLICY_V1, offloadConnectMillisecondsV1, offloadStatusMillisecondsV1, offloadProbeMillisecondsV1, offloadQueueMillisecondsV1, offloadGateModeV1 } from "../../📐️policy/🟦️.ts";
import { fleetIdleMemoV1, finalPreviewMegabytesV1, offloadGateV1, offloadOverheadSampleV1, readOffloadOverheadV1, worthARoundTripV1, writeOffloadOverheadV1, writeUnitCostV1 } from "../../🚦️admission/🟦️.ts";
import vectors from "./🔣️.json" with { type: "json" };

const roots: string[] = [], fresh = (): string => { const root = mkdtempSync(join(tmpdir(), "semio-gate-")); roots.push(root); return root; };
afterAll(() => { for (const root of roots) rmSync(root, { recursive: true, force: true }); });

test("the offload gate follows the language-neutral vectors, asking only the signals it needs, local first", async () => {
  expect(vectors.queueThresholdMilliseconds).toBe(OFFLOAD_POLICY_V1.limits.queueThresholdMilliseconds);
  expect(vectors.unmeasuredWaitMilliseconds).toBe(OFFLOAD_POLICY_V1.limits.unmeasuredWaitMilliseconds);
  expect(vectors.finalsWaitMilliseconds).toBe(OFFLOAD_POLICY_V1.finals.waitMilliseconds);
  expect(vectors.fleetIdleOverheadPercent).toBe(OFFLOAD_POLICY_V1.limits.fleetIdleOverheadPercent);
  expect(vectors.saturationLoadPerCore).toBe(OFFLOAD_POLICY_V1.limits.saturationLoadPerCore);
  for (const row of vectors.cases as Record<string, any>[]) {
    const asked: string[] = [];
    const answer = await offloadGateV1({
      mode: row.mode as "distribute" | "pin" | "never", door: row.door, fleetRequired: row.fleetRequired,
      expensive: () => { asked.push("expensive"); return row.expensive; },
      workerFits: async (waitMilliseconds) => { asked.push("fits"); expect(waitMilliseconds, row.name).toBe(vectors.finalsWaitMilliseconds); return row.fits; },
      localSlot: async (waitMilliseconds) => { asked.push(waitMilliseconds === 0 ? "slot-now" : "slot-wait"); if (waitMilliseconds > 0) expect(waitMilliseconds, row.name).toBe(vectors.unmeasuredWaitMilliseconds); return waitMilliseconds === 0 ? row.slotNow : row.slotWait; },
      beyondHost: () => { asked.push("beyond-host"); return row.beyondHost === true; },
      ...row.small === undefined ? {} : { small: () => { asked.push("small"); return row.small as boolean; } },
      worth: () => { asked.push("worth"); return row.worth as "worth" | "cheap" | "unmeasured"; },
      ...row.worthIdle === undefined ? {} : { worthWhenIdle: () => { asked.push("worth-idle"); return row.worthIdle as "worth" | "cheap" | "unmeasured"; } },
      ...row.saturated === undefined ? {} : { saturated: () => { asked.push("saturated"); return row.saturated as boolean; } },
      ...row.fleetFirst === undefined ? {} : { fleetFirst: async () => { asked.push("fleet-first"); return { place: row.fleetFirst ? "remote" as const : "local" as const }; } },
      ...row.fleetIdle === undefined ? {} : { fleetIdle: async () => { asked.push("fleet-idle"); return row.fleetIdle as boolean; } },
      slotQueueMilliseconds: () => { asked.push("slot"); return row.slotQueueMilliseconds; },
      host: async () => { asked.push("host"); return row.host as "admit" | "wait"; },
      broker: async () => { asked.push("broker"); return row.broker as "admit" | "wait" | "unknown"; },
    });
    expect(answer, row.name).toEqual({ offload: row.offload, queue: row.queue, reason: row.reason as never, ...row.fleet === undefined ? {} : { fleet: row.fleet } });
    expect(asked, row.name).toEqual(row.asked);
  }
});

test("the round trip test compares the recorded local compile time with the measured overhead of a round trip, else the authored floor", () => {
  for (const row of vectors.worthCases) {
    expect(row.floor, row.name).toBe(OFFLOAD_POLICY_V1.limits.roundTripMilliseconds);
    const root = fresh();
    if (row.cost !== null) writeUnitCostV1(root, "unit", row.cost);
    if (row.overhead !== null) writeOffloadOverheadV1(root, row.overhead);
    expect(worthARoundTripV1(root, "unit", (row as { loadPerCore?: number }).loadPerCore, undefined, (row as { overheadPercent?: number }).overheadPercent), row.name).toBe(row.worth as never);
  }
});

test("the overhead of a round trip is measured without the time the unit queued at the fleet", () => {
  for (const row of vectors.overheadCases) expect(offloadOverheadSampleV1(row), row.name).toBe(row.overhead);
});

test("the overhead estimate follows the fleet: it starts at the first measurement and moves halfway to each new one, and bad values are ignored", () => {
  const root = fresh();
  expect(readOffloadOverheadV1(root)).toBe(OFFLOAD_POLICY_V1.limits.roundTripMilliseconds);
  writeOffloadOverheadV1(root, 10000);expect(readOffloadOverheadV1(root)).toBeCloseTo(10000, 0);
  writeOffloadOverheadV1(root, 20000);expect(readOffloadOverheadV1(root)).toBeCloseTo(15000, 0);
  writeOffloadOverheadV1(root, Number.NaN);writeOffloadOverheadV1(root, -1);expect(readOffloadOverheadV1(root)).toBeCloseTo(15000, 0);
});

test("the offload gate agrees with an independent model over every combination of its signals", async () => {
  const rows: Record<string, unknown>[] = [];
  for (const mode of ["never", "pin", "distribute"]) for (const expensive of [false, true]) for (const fits of [false, true]) for (const beyondHost of [false, true]) for (const slotNow of [false, true]) for (const slotWait of [false, true]) for (const door of [false, true]) for (const worth of ["worth", "cheap", "unmeasured"]) for (const slotQueueMilliseconds of [0, 1499, 1500]) for (const host of ["admit", "wait", "held"]) for (const broker of ["admit", "wait", "unknown"]) rows.push({ mode, expensive, fits, beyondHost, slotNow, slotWait, door, worth, slotQueueMilliseconds, host, broker });
  rows.push(...vectors.cases.filter(row=>row.fleetRequired));
  for (const small of [false, true]) for (const slotNow of [false, true]) for (const door of [false, true]) for (const worth of ["worth", "cheap"]) for (const slotQueueMilliseconds of [0, 1500]) for (const host of ["admit", "wait", "held"]) for (const broker of ["admit", "wait"]) for (const fleetIdle of [false, true]) for (const fleetFirst of [false, true]) rows.push({ mode: "distribute", expensive: false, fits: false, beyondHost: false, small, slotNow, slotWait: false, door, worth, slotQueueMilliseconds, host, broker, fleetIdle, fleetFirst });
  for (const slotNow of [false, true]) for (const worth of ["worth", "cheap", "unmeasured"]) for (const slotQueueMilliseconds of [0, 1500]) for (const host of ["admit", "wait", "held"]) for (const broker of ["admit", "wait"]) for (const fleetIdle of [false, true]) for (const worthIdle of [undefined, "worth", "cheap"]) rows.push({ mode: "distribute", expensive: false, fits: false, beyondHost: false, slotNow, slotWait: false, door: false, worth, slotQueueMilliseconds, host, broker, fleetIdle, worthIdle });
  for (const fleetFirst of [false, true]) for (const expensive of [false, true]) for (const fits of [false, true]) for (const slotNow of [false, true]) for (const worth of ["worth", "cheap", "unmeasured"]) for (const host of ["admit", "held"]) for (const fleetIdle of [undefined, false, true]) rows.push({ mode: "distribute", expensive, fits, beyondHost: false, slotNow, slotWait: false, door: false, worth, slotQueueMilliseconds: 0, host, broker: "admit", fleetFirst, fleetIdle });
  const worthRows = vectors.worthCases.map(row => ({ cost: row.cost, overhead: row.overhead ?? row.floor, loadPerCore: (row as { loadPerCore?: number }).loadPerCore ?? 0, overheadPercent: (row as { overheadPercent?: number }).overheadPercent ?? 100 }));
  const result = spawnSync(testPythonV1() ?? "python3", ["-I", fileURLToPath(new URL("./🐍️.py", import.meta.url))], { input: JSON.stringify({ threshold: OFFLOAD_POLICY_V1.limits.queueThresholdMilliseconds, rows, worthRows, overheadRows: vectors.overheadCases, connectRows: vectors.connectCases, connectMilliseconds: vectors.connectMilliseconds, connectMaximumMilliseconds: vectors.connectMaximumMilliseconds, statusRows: vectors.statusCases, statusMilliseconds: vectors.statusMilliseconds, statusMaximumMilliseconds: vectors.statusMaximumMilliseconds, probeRows: vectors.probeCases, probeMilliseconds: vectors.probeMilliseconds, probeMaximumMilliseconds: vectors.probeMaximumMilliseconds, queueRows: vectors.queueCases, queueMilliseconds: vectors.queueMilliseconds, queueMaximumMilliseconds: vectors.queueMaximumMilliseconds }), encoding: "utf8", maxBuffer: 1 << 26 });
  expect(result.status, result.stderr).toBe(0);
  const answered = JSON.parse(result.stdout) as { gate: [boolean, boolean, string, string?][]; worth: string[]; overhead: number[]; connect: number[]; status: number[]; probe: number[]; queue: number[] };
  const model = answered.gate;
  expect(answered.worth).toEqual(vectors.worthCases.map(row => row.worth));
  expect(answered.overhead).toEqual(vectors.overheadCases.map(row => row.overhead));
  expect(vectors.connectMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.connectMilliseconds);
  expect(vectors.connectMaximumMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.connectMaximumMilliseconds);
  expect(answered.connect).toEqual(vectors.connectCases.map(row => row.connect));
  expect(answered.status).toEqual(vectors.statusCases.map(row => row.status));
  expect(answered.probe).toEqual(vectors.probeCases.map(row => row.probe));
  expect(answered.queue).toEqual(vectors.queueCases.map(row => row.queue));
  expect(vectors.queueMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.queueMilliseconds);
  expect(vectors.queueMaximumMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.queueMaximumMilliseconds);
  for (const row of vectors.queueCases) expect(offloadQueueMillisecondsV1(row.loadPerCore ?? Number.NaN), row.name).toBe(row.queue);
  expect(vectors.probeMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.probeMilliseconds);
  expect(vectors.probeMaximumMilliseconds).toBe(OFFLOAD_POLICY_V1.timeouts.probeMaximumMilliseconds);
  for (const row of vectors.probeCases) expect(offloadProbeMillisecondsV1(row.loadPerCore ?? Number.NaN), row.name).toBe(row.probe);
  expect(vectors.statusMilliseconds).toBe(OFFLOAD_POLICY_V1.limits.fleetStatusMilliseconds);
  expect(vectors.statusMaximumMilliseconds).toBe(OFFLOAD_POLICY_V1.limits.fleetStatusMaximumMilliseconds);
  expect(vectors.idleStaleMilliseconds).toBe(OFFLOAD_POLICY_V1.limits.fleetIdleStaleMilliseconds);
  for (const row of vectors.statusCases) expect(offloadStatusMillisecondsV1(row.loadPerCore ?? Number.NaN), row.name).toBe(row.status);
  for (const row of vectors.connectCases) expect(offloadConnectMillisecondsV1(row.loadPerCore ?? Number.NaN), row.name).toBe(row.connect);
  expect(model.length).toBe(rows.length);
  for (const [index, row] of rows.entries()) {
    const answer = await offloadGateV1({ mode: row.mode as never, door: row.door as boolean, fleetRequired: row.fleetRequired === true, expensive: () => row.expensive as boolean, ...row.small === undefined ? {} : { small: () => row.small as boolean }, workerFits: async () => row.fits as boolean, localSlot: async (wait) => wait === 0 ? row.slotNow as boolean : row.slotWait as boolean, worth: () => row.worth as never, ...row.worthIdle === undefined ? {} : { worthWhenIdle: () => row.worthIdle as never }, beyondHost: () => row.beyondHost === true, ...row.fleetFirst === undefined ? {} : { fleetFirst: async () => ({ place: row.fleetFirst ? "remote" as const : "local" as const }) }, ...row.fleetIdle === undefined ? {} : { fleetIdle: async () => row.fleetIdle as boolean }, slotQueueMilliseconds: () => row.slotQueueMilliseconds as number, host: async () => row.host as never, broker: async () => row.broker as never });
    expect<unknown>([answer.offload, answer.queue, answer.reason, ...answer.fleet === undefined ? [] : [answer.fleet]], JSON.stringify(row)).toEqual(model[index]!.filter(part => part !== null));
  }
});

test("final-only keeps strict fleet-required admission and the existing final fallback",async()=>{
 const no=async()=>false,admit=async()=>"admit" as const,common={mode:offloadGateModeV1("finals"),door:false,expensive:()=>true,workerFits:no,localSlot:no,worth:()=>"worth" as const,slotQueueMilliseconds:()=>0,host:admit,broker:admit};
 expect(await offloadGateV1({...common,fleetRequired:true})).toEqual({offload:true,queue:true,reason:"fleet-required"});
 expect(await offloadGateV1(common)).toEqual({offload:false,queue:false,reason:"final-wait"});
 expect(await offloadGateV1({...common,beyondHost:()=>true})).toEqual({offload:true,queue:true,reason:"final-beyond-host"});
});

test("explicit finals use a positive broker preview without treating it as measured peak",async()=>{
 const {Database}=await import("bun:sqlite"),fixture=await import("./📊️final-preview.json",{with:{type:"json"}}),db=new Database(":memory:");
 const validate=new Ajv({strict:true}).addSchema(headroomSchema).getSchema(`${headroomSchema.$id}#/definitions/HeadroomV1`)!;
 try{
  const model=db.query<{selected:number;reason:string},[number,number,number|null,number,number]>("select case when ?1=1 and ?2=1 and ?3>0 and ?3=cast(?3 as integer) and ?3<=?5*1048576 then 1 else 0 end selected, case when ?1=1 and ?2=1 and ?3>0 and ?3=cast(?3 as integer) and ?3<=?5*1048576 then case when ?4=1 then 'final' else 'final-wait' end else 'local-slot' end reason");
  for(const row of fixture.default.cases){const expected=model.get(Number(row.finals),Number(row.wait),row.bytes,Number(row.fits),OFFLOAD_POLICY_V1.peak.maximumMegabytes)!;const reservation=finalPreviewMegabytesV1(row.finals,true,row.wait,row.bytes??undefined);expect(reservation!==undefined,row.id).toBe(expected.selected===1);if(reservation!==undefined)expect(reservation,row.id).toBe(Math.ceil(row.bytes!/1048576));const answer=await offloadGateV1({mode:"distribute",door:false,priorityFinal:async()=>reservation!==undefined,expensive:()=>false,workerFits:async()=>row.fits,localSlot:async()=>true,worth:()=>row.worth as "cheap"|"unmeasured",slotQueueMilliseconds:()=>0,host:async()=>"admit",broker:async()=>"admit"});expect(answer.reason,row.id).toBe((row.expected) as never);expect(answer.reason,row.id).toBe((expected.reason) as never);}
  expect(finalPreviewMegabytesV1(true,false,true,4294967296)).toBeUndefined();
  expect(finalPreviewMegabytesV1(true,true,true,4294967297)).toBe(4097);
  for(const row of fixture.default.headroom){const reply={v:1,op:"headroom",wait:true,predictedBytes:row.value};expect(validate(reply),JSON.stringify(row)).toBe(row.valid);expect(readBrokerHeadroomV1(reply)!==undefined,JSON.stringify(row)).toBe(row.valid);}
 }finally{db.close();}
});

test("the fleet state that names every local-slot refusal is asked of the scheduler once per memo window, not once per unit", async () => {
  const root = fresh();
  let asked = 0, slots: number | null = 3;
  const ask = async () => { asked++; return slots; };
  expect(await fleetIdleMemoV1(root, 1000, ask)).toBe(3);
  expect(await fleetIdleMemoV1(root, 1000 + OFFLOAD_POLICY_V1.limits.fleetIdleMemoMilliseconds - 1, ask)).toBe(3);
  expect(asked).toBe(1);
  slots = 0;
  expect(await fleetIdleMemoV1(root, 1000 + OFFLOAD_POLICY_V1.limits.fleetIdleMemoMilliseconds, ask)).toBe(0);
  slots = 7;
  expect(await fleetIdleMemoV1(root, 5000, ask)).toBe(7);
  slots = null;
  const late = 5000 + OFFLOAD_POLICY_V1.limits.fleetIdleMemoMilliseconds;
  expect(await fleetIdleMemoV1(root, late, ask), "an unanswered question is stood in for by the last answer").toBe(7);
  expect(await fleetIdleMemoV1(root, late + 1, ask), "an unknown answer is not remembered: the question is asked again").toBe(7);
  expect(asked).toBe(5);
  expect(await fleetIdleMemoV1(root, 5000 + OFFLOAD_POLICY_V1.limits.fleetIdleStaleMilliseconds + 1, ask), "the last answer stands in only for the stale window").toBeNull();
  expect(asked).toBe(6);
});
