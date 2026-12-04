import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { componentBatchesV1, NATIVE_BUILD_DRIVER_POLICY_V1 } from "../../🟦️.ts";
import fixture from "../../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import scenarios from "./🧫️fixtures/🔣️.json" with { type: "json" };
import cachePolicy from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with { type: "json" };
import { admitPassStorageV1, NativeBuildStorageShortfallV1, laneStorageShortfallDeviceV1, mountHeadroomV1, measureWriteMountsV1, batchAdditionsV1, COMPONENT_STORAGE_GATE_POLICY_V1 as policy, describeStorageGateV1, learnedBatchBytesV1, readStorageGrowthV1, recordStorageGrowthV1, storageChargeBytesV1, storageGateV1, storageGrowDecisionV1, storageGrowthKeyV1, type StorageGatePortsV1, type StorageRunV1 } from "../🟦️.ts";

const oracle = fileURLToPath(new URL("./🐍️oracle/🐍️.py", import.meta.url));
const python = (cases: unknown): unknown[] => { const result = spawnSync(testPythonV1() ?? "python3", ["-I", oracle], { input: JSON.stringify(cases), encoding: "utf8", maxBuffer: 1 << 26 }); expect(result.status, result.stderr).toBe(0); return JSON.parse(result.stdout); };
const GiB = 1024 ** 3, MiB = 1024 ** 2;
const scratch = (): string => mkdtempSync(join(tmpdir(), "o26-"));

test("only a quiet owned lane that uniquely constrains the pass can request growth", () => {
  const valid = new Ajv().compile(schema.definitions.LaneShortfall), db = new Database(":memory:");
  db.run("CREATE TABLE mount(device TEXT, available INTEGER)");
  for (const hostBytes of [9, 10, 20]) for (const laneBytes of [9, 10, 20]) for (const otherBytes of [9, 10, 20]) for (const started of [0, 1]) for (const same of [false, true]) for(const serial of [false,true]) {
    const facts = { laneDevice: "lane", homeDevice: same ? "lane" : "home", hostBytes, neededBytes: 10, started, serial, mounts: [{ device: "lane", available: laneBytes }, { device: "other", available: otherBytes }] };
    expect(valid(facts)).toBe(true);
    db.run("DELETE FROM mount");
    for (const row of facts.mounts) db.run("INSERT INTO mount VALUES (?, ?)", [row.device, row.available]);
    const expected = db.query("SELECT CASE WHEN ? = 1 AND ? = 0 AND ? <> ? AND ? >= ? AND EXISTS (SELECT 1 FROM mount WHERE device = ? AND available < ?) AND NOT EXISTS (SELECT 1 FROM mount WHERE device <> ? AND available < ?) THEN ? ELSE NULL END AS device").get(Number(serial), started, facts.laneDevice, facts.homeDevice, hostBytes, 10, "lane", 10, "lane", 10, "lane") as {device: string | null};
    expect(laneStorageShortfallDeviceV1(facts) ?? null).toBe(expected.device);
  }
  db.close();
});

type World = { headroom: number; running: StorageRunV1[]; settled: Promise<void>[]; log: string[]; slept: number; grown: number[]; reclaimed: number[]; clock: number; held: number; cancelled: boolean; hostFree: number | undefined; imageBytes: number };
function world(over: Partial<World> = {}): World { return { headroom: 0, running: [], settled: [], log: [], slept: 0, grown: [], reclaimed: [], clock: 0, held: 0, cancelled: false, hostFree: undefined, imageBytes: 80 * GiB, ...over }; }
function ports(state: World, over: Partial<StorageGatePortsV1> & Pick<StorageGatePortsV1, "predictedBytes">): StorageGatePortsV1 {
  return { pass: "release-00-b1", measured: true, reserveBytes: 2 * GiB, headroom: () => state.headroom, running: () => state.running, settled: () => state.settled, reconcile: () => undefined, hold: () => { state.held++; }, check: () => { if (state.cancelled) throw new Error("cancelled"); }, log: (line) => state.log.push(line), now: () => state.clock, sleep: async (ms) => { state.slept++; state.clock += ms; }, pollMilliseconds: 5, progressMilliseconds: 100, ...over };
}

test("the final storage refusal carries the attributed writer and exact required free space",async()=>{
 const state=world({headroom:5*GiB});let asked=0;
 try{await admitPassStorageV1(ports(state,{predictedBytes:8*GiB,laneShortfall:needed=>{asked=needed;return "lane";}}));throw Error("expected refusal");}
 catch(error){expect(error).toBeInstanceOf(NativeBuildStorageShortfallV1);expect((error as NativeBuildStorageShortfallV1).laneDevice).toBe("lane");expect((error as NativeBuildStorageShortfallV1).minimumFreeBytes).toBe(10*GiB);expect(asked).toBe(10*GiB);}
});

test("the gate laws are the ones of the Python model for every state of a generated grid, and the spec vectors hold", () => {
  expect(storageChargeBytesV1({ predictedBytes: 100, writtenBytes: 30 })).toBe(70);
  expect(storageChargeBytesV1({ predictedBytes: 100, writtenBytes: 130 })).toBe(0);
  expect(storageGateV1({ headroomBytes: 10, reserveBytes: 2, predictedBytes: 8, running: [] })).toEqual({ admitted: true, neededBytes: 10, chargedBytes: 0, freeBytes: 10, shortBytes: 0 });
  expect(storageGateV1({ headroomBytes: 10, reserveBytes: 2, predictedBytes: 9, running: [{ id: "a", predictedBytes: 5, writtenBytes: 1 }] })).toEqual({ admitted: false, neededBytes: 11, chargedBytes: 4, freeBytes: 6, shortBytes: 5 });
  const cases: unknown[] = [];
  for (const headroom of [-5, 0, 7, 10, 40, 100]) for (const reserve of [0, 2]) for (const predicted of [0, 8, 30, 60]) for (const running of [[], [{ id: "a", predicted: 50, written: 0 }], [{ id: "a", predicted: 50, written: 50 }, { id: "b", predicted: 20, written: 30 }], [{ id: "a", predicted: 50, written: 20 }, { id: "b", predicted: 20, written: 5 }, { id: "c", predicted: 10, written: 10 }]]) cases.push({ kind: "gate", headroom, reserve, predicted, running });
  const gates = cases.length;
  for (const running of [0, 1, 3]) for (const hostFree of [undefined, 0, 50, 90, 150, 400]) for (const need of [1, 3, 20, 70]) for (const hostReserve of [0, 72]) cases.push({ kind: "grow", running, hostFree: hostFree === undefined ? null : hostFree, need, hostReserve, image: 80, align: 1, initial: 1 });
  const grows = cases.length - gates;
  for (const rows of [null, [], [40], [30, 50], [10, 20, 30, 40, 100], [7, 7, 7]]) for (const measured of [true, false]) cases.push({ kind: "learned", rows, bytes: 99, measured });
  cases.push({ kind: "additions", present: ["a", "b"], identities: ["b", "c", "d"] }, { kind: "additions", present: [], identities: ["x"] });
  const expected = python(cases.map((row: any) => row.kind === "gate" ? { ...row, running: row.running.map((r: any) => ({ id: r.id, predicted: r.predicted, written: r.written })) } : row));
  expect(cases.length).toBeGreaterThan(280);
  cases.forEach((row: any, index) => {
    const answer = expected[index] as any;
    if (row.kind === "gate") expect(storageGateV1({ headroomBytes: row.headroom, reserveBytes: row.reserve, predictedBytes: row.predicted, running: row.running.map((r: any) => ({ id: r.id, predictedBytes: r.predicted, writtenBytes: r.written })) }), JSON.stringify(row)).toEqual(answer);
    else if (row.kind === "grow") expect(storageGrowDecisionV1({ needBytes: row.need, running: row.running, imageBytes: row.image, hostFreeBytes: row.hostFree ?? undefined, hostReserveBytes: row.hostReserve, alignBytes: row.align, initialBytes: row.initial }), JSON.stringify(row)).toEqual(answer);
    else if (row.kind === "learned") expect(learnedBatchBytesV1({ bytes: row.bytes, measured: row.measured }, row.rows ?? undefined), JSON.stringify(row)).toEqual(answer);
    else { const present = new Set<string>(row.present); expect({ added: [...batchAdditionsV1(new Set<string>(row.identities), present)].sort(), present: [...present].sort() }).toEqual(answer); }
  });
  expect(grows).toBe(144);
});

test("the play case: a second pass starts while the first runs because only what the first still has to write is charged, not its whole prediction", async () => {
  const state = world({ headroom: 47.7 * GiB, running: [{ id: "release-00-b0", predictedBytes: 51.3 * GiB, writtenBytes: 33.7 * GiB }] });
  const old = 47.7 * GiB - 51.3 * GiB;
  expect(old).toBeLessThan(24 * GiB);
  const gate = await admitPassStorageV1(ports(state, { predictedBytes: 24 * GiB }));
  expect(gate.admitted).toBe(true);
  expect(gate.chargedBytes).toBeCloseTo(17.6 * GiB, -6);
  expect(state.slept).toBe(0);
  expect(state.held).toBe(1);
  expect(state.log).toEqual([]);
});

test("a stale mounted figure is reconciled before waiting for a previous reclaim", async () => {
  const row = scenarios.staleMountedAvailability;
  const predicted = row.predictedMiB * MiB, reserve = row.reserveMiB * MiB;
  const state = world({ headroom: row.reportedMiB * MiB, settled: [new Promise(() => undefined)] });
  const [before, after] = python([row.reportedMiB, row.reconciledMiB].map(headroom => ({ kind: "gate", headroom: headroom * MiB, reserve, predicted, running: [] }))) as { admitted: boolean }[];
  expect(before!.admitted).toBe(false);
  expect(after!.admitted).toBe(true);
  const gate = await admitPassStorageV1(ports(state, {
    predictedBytes: predicted, reserveBytes: reserve,
    reconcile: () => { state.headroom = row.reconciledMiB * MiB; },
    sleep: async () => { throw Error("storage waited on a reclaim with sufficient reconciled space"); },
  }));
  expect(gate).toEqual(after as typeof gate);
  expect(state.held).toBe(1);
});

test("written bytes are charged once: a pass that wrote its whole prediction charges nothing, one that wrote more never charges below zero", async () => {
  for (const written of [60 * GiB, 80 * GiB]) {
    const state = world({ headroom: 30 * GiB, running: [{ id: "release-00-b0", predictedBytes: 60 * GiB, writtenBytes: written }] });
    const gate = await admitPassStorageV1(ports(state, { predictedBytes: 20 * GiB }));
    expect(gate.chargedBytes).toBe(0);
    expect(gate.freeBytes).toBe(30 * GiB);
  }
});

test("a pass the room cannot hold parks, says needed, charged, free and what releases it in English and German, and resumes when the running pass settles", async () => {
  const state = world({ headroom: 30 * GiB, running: [{ id: "release-00-b0", predictedBytes: 50 * GiB, writtenBytes: 10 * GiB }] });
  let settle = (): void => undefined;
  state.settled = [new Promise<void>((accept) => { settle = accept; })];
  const waiting = admitPassStorageV1(ports(state, { predictedBytes: 8 * GiB, sleep: async (ms) => { state.slept++; state.clock += ms; await new Promise((accept) => setTimeout(accept, 2)); if (state.slept === 3) { state.running = []; state.headroom = 52 * GiB; state.settled = []; settle(); } } }));
  const gate = await waiting;
  expect(gate.admitted).toBe(true);
  expect(state.slept).toBeGreaterThanOrEqual(3);
  expect(state.held).toBe(1);
  expect(state.log.length).toBeGreaterThanOrEqual(1);
  const line = state.log[0]!;
  expect(line).toContain("release-00-b1 waits for storage: it needs 10240 MiB (8192 MiB still to write + 2048 MiB reserve), -10240 MiB are free after 40960 MiB are charged to 1 running pass(es)");
  expect(line).toContain("(10240 MiB so far)");
  expect(line).toContain("it starts when 20480 MiB more are free");
  expect(line).toContain("release-00-b1 wartet auf Speicher: es braucht 10240 MiB (8192 MiB noch zu schreiben + 2048 MiB Reserve)");
  expect(line).toContain("das Image wächst nur, solange kein Durchgang darauf läuft");
  expect(describeStorageGateV1("waiting", { pass: "p", needed: 1, predicted: 1, reserve: 1, free: 1, charged: 1, short: 1, running: 1, written: 1, unmeasured: 1 }, { key: "busy", values: {} })).toContain("unmeasured units estimated by kind");
});

test("the wait line is printed once per progress interval, not at every poll, and cancellation ends a parked wait", async () => {
  const state = world({ headroom: 5 * GiB, running: [{ id: "release-00-b0", predictedBytes: 50 * GiB, writtenBytes: 0 }] });
  state.settled = [new Promise<void>(() => undefined)];
  let sleeps = 0;
  const parked = admitPassStorageV1(ports(state, { predictedBytes: 8 * GiB, progressMilliseconds: 50, pollMilliseconds: 10, sleep: async (ms) => { sleeps++; state.clock += ms; await new Promise((accept) => setTimeout(accept, 1)); if (sleeps === 30) state.cancelled = true; } }));
  await expect(parked).rejects.toThrow("cancelled");
  expect(state.log.length).toBe(Math.floor(29 * 10 / 50) + 1);
  expect(state.held).toBe(0);
});

test("with nothing running the gate asks the collector once, then grows the image when the host keeps its reserve, and admits", async () => {
  const state = world({ headroom: 20 * GiB, hostFree: 400 * GiB });
  const grow = { facts: () => ({ imageBytes: state.imageBytes, hostFreeBytes: state.hostFree }), run: async (target: number) => { state.grown.push(target); state.headroom += target - state.imageBytes; state.imageBytes = target; } };
  const gate = await admitPassStorageV1(ports(state, { predictedBytes: 40 * GiB, reclaim: async ({ needBytes }) => { state.reclaimed.push(needBytes); }, grow }));
  expect(gate.admitted).toBe(true);
  expect(state.reclaimed).toEqual([22 * GiB]);
  expect(state.grown).toEqual([102 * GiB]);
  expect(state.held).toBe(1);
  expect(state.log.some((line) => line.includes("the image grew by 22528 MiB to 104448 MiB") && line.includes("das Image wuchs um 22528 MiB auf 104448 MiB"))).toBe(true);
  expect(state.log.some((line) => line.includes("short of its predicted footprint") && line.includes("fehlen zum vorhergesagten Platzbedarf"))).toBe(true);
});

test("the image never grows into the host reserve: a refusal names what the host would keep, in both languages", async () => {
  const state = world({ headroom: 20 * GiB, hostFree: 90 * GiB });
  const grow = { facts: () => ({ imageBytes: state.imageBytes, hostFreeBytes: state.hostFree }), run: async () => { state.grown.push(1); } };
  await expect(admitPassStorageV1(ports(state, { predictedBytes: 40 * GiB, grow }))).rejects.toThrow(/Native build storage refused: release-00-b1 needs 43008 MiB \(40960 MiB predicted \+ 2048 MiB reserve\), 20480 MiB remain after 0 MiB charged to 0 running pass\(es\) settled.*growing by 22528 MiB would leave the host 69568 MiB free, below its 73728 MiB reserve.*Speicher des Native-Builds abgelehnt.*unter seiner Reserve von 73728 MiB/su);
  expect(state.grown).toEqual([]);
  expect(state.held).toBe(0);
  expect(storageGrowDecisionV1({ needBytes: 1, running: 1, imageBytes: 80 * GiB, hostFreeBytes: 900 * GiB, hostReserveBytes: policy.growHostReserveBytes, alignBytes: policy.growAlignBytes, initialBytes: policy.growInitialBytes }).kind).toBe("busy");
  expect(storageGrowDecisionV1({ needBytes: 1, running: 0, imageBytes: 80 * GiB, hostFreeBytes: undefined, hostReserveBytes: policy.growHostReserveBytes, alignBytes: policy.growAlignBytes, initialBytes: policy.growInitialBytes }).kind).toBe("host-unknown");
});

test("a failed grow is stated and the pass is refused, the image is not assumed bigger", async () => {
  const state = world({ headroom: 20 * GiB, hostFree: 400 * GiB });
  const grow = { facts: () => ({ imageBytes: state.imageBytes, hostFreeBytes: state.hostFree }), run: async () => { throw new Error("hdiutil: resize failed\nsecond line"); } };
  await expect(admitPassStorageV1(ports(state, { predictedBytes: 40 * GiB, grow }))).rejects.toThrow(/the grow failed: hdiutil: resize failed.*das Wachsen schlug fehl: hdiutil: resize failed/su);
  expect(state.held).toBe(0);
});

test("with no grower the refusal still states why, and a pass the room holds is admitted at once without any wait line", async () => {
  const state = world({ headroom: 10 * GiB });
  const refusal = admitPassStorageV1(ports(state, { predictedBytes: 40 * GiB }));
  await expect(refusal).rejects.toThrow(/no image grow is available here.*hier ist kein Wachsen des Images verfügbar/su);
  await expect(refusal).rejects.toMatchObject({ minimumFreeBytes: 42 * GiB });
  const fits = world({ headroom: 50 * GiB });
  expect((await admitPassStorageV1(ports(fits, { predictedBytes: 40 * GiB }))).admitted).toBe(true);
  expect(fits.log).toEqual([]);
});

test("a later batch of the shared build directory adds only the units no earlier batch accounted: the increment is its own units, the shared dependencies are counted once", () => {
  const vector = JSON.parse(JSON.stringify(fixture.batches));
  const whole = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 1_000_000, vector.footprints)[0]!;
  const split = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 460, vector.footprints);
  expect(split.map((row) => row.bytes)).toEqual([450, 565]);
  const present = new Set<string>();
  const increments = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 460, vector.footprints, present);
  expect(increments.map((row) => row.pass.id)).toEqual(["release-00-b0", "release-00-b1"]);
  expect(increments[0]!.bytes).toBe(450);
  expect(increments[1]!.bytes).toBe(whole.bytes - 450);
  expect(increments.reduce((sum, row) => sum + row.bytes, 0)).toBe(whole.bytes);
  expect(present.size).toBeGreaterThan(0);
});

test("the growth ledger raises but never discounts the computed footprint; torn lines and non-positive rows are ignored", () => {
  const root = scratch();
  try {
    const pass = { profile: "release", target: "wasm32-wasip2", packages: [{ name: "b" }, { name: "a" }] };
    const key = storageGrowthKeyV1(pass);
    expect(key).toBe("release|wasm32-wasip2|a,b");
    expect(readStorageGrowthV1(root).size).toBe(0);
    recordStorageGrowthV1(root, key, 0, 1);
    recordStorageGrowthV1(root, key, 30 * GiB, 2);
    writeFileSync(join(root, policy.ledgerFile), `{"v":1,"key":"${key}","bytes":${30 * GiB},"atMs":2}\n{"v":1,"key":"torn`, { flag: "w" });
    recordStorageGrowthV1(root, key, 36 * GiB, 3);
    const rows = readStorageGrowthV1(root).get(key)!;
    expect(rows).toEqual([30 * GiB]);
    recordStorageGrowthV1(root, key, 40 * GiB, 4);
    const both = readStorageGrowthV1(root).get(key)!;
    expect(learnedBatchBytesV1({ bytes: 51 * GiB, measured: false }, rows)).toEqual({ bytes: 51 * GiB, measured: false });
    expect(learnedBatchBytesV1({ bytes: 51 * GiB, measured: false }, both)).toEqual({ bytes: 51 * GiB, measured: false });
    expect(learnedBatchBytesV1({ bytes: 10 * GiB, measured: false }, both).bytes).toBeGreaterThan(10 * GiB);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("unverified old output never reduces a batch prediction", () => {
  const validate = new Ajv({strict:true}).compile({...schema, $ref:"#/definitions/UnverifiedPresentCase"});
  const driver = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  expect(driver).toContain("batches = planned;");
  expect(driver).not.toContain("creditPresentBytesV1");
  for (const row of scenarios.unverifiedPresent) {
    expect(validate(row)).toBe(true);
    const facts = {headroomBytes:row.headroomMiB*MiB,reserveBytes:row.reserveMiB*MiB,predictedBytes:row.predictedMiB*MiB,running:[]};
    const independent = python([{kind:"gate",headroom:facts.headroomBytes,reserve:facts.reserveBytes,predicted:facts.predictedBytes,running:[]}])[0];
    const result = storageGateV1(facts);
    expect(independent).toEqual(result);
    expect(result.admitted).toBe(row.admitted);
  }
});

test("the refused stdio component build is admitted by growing the image by what is short, while the host keeps its reserve, and the Python model agrees", async () => {
  const row = scenarios.stdioComponent, tight = scenarios.hostTight;
  for (const [scenario, host] of [[row, row], [tight, tight]] as const) {
    const model = python([{ kind: "admit", predicted: scenario.predictedMiB * MiB, reserve: scenario.reserveMiB * MiB, remain: scenario.remainMiB * MiB, running: scenario.running, hostFree: scenario.hostFreeGiB * GiB, image: scenario.imageGiB * GiB, align: policy.growAlignBytes, initial: policy.growInitialBytes, hostReserve: policy.growHostReserveBytes }])[0] as any;
    const state = world({ headroom: scenario.remainMiB * MiB, hostFree: host.hostFreeGiB * GiB, imageBytes: scenario.imageGiB * GiB });
    const grow = { facts: () => ({ imageBytes: state.imageBytes, hostFreeBytes: state.hostFree }), run: async (target: number) => { state.grown.push(target); state.headroom += target - state.imageBytes; state.imageBytes = target; } };
    const attempt = admitPassStorageV1(ports(state, { pass: "prototype-00", measured: false, predictedBytes: scenario.predictedMiB * MiB, grow }));
    if (model.admitted) { await attempt; expect(state.grown.length).toBe(1); expect(state.grown[0]! - scenario.imageGiB * GiB).toBe(model.addedBytes); expect(model.addedBytes / MiB).toBe((scenario as typeof row).expected.addedMiB); }
    else { await expect(attempt).rejects.toThrow(/Native build storage refused: prototype-00 needs 30271 MiB/u); expect(state.grown).toEqual([]); }
    expect(model.how).toBe(scenario.expected.how === "grow" ? "grow" : scenario.expected.how);
    expect(model.admitted).toBe(scenario.expected.admitted);
  }
});

test("unmeasured units are estimated by the median of their kind, so a heavy-tailed pool of crates does not inflate a build of a thousand small ones, and the Python model agrees", () => {
  const vector = JSON.parse(JSON.stringify(fixture.batches).replaceAll("path+file:///w", "path+" + pathToFileURL(resolve("/w")).href)), pool = scenarios.poolEstimate;
  const model = python([{ kind: "estimate", pool: [90, 100, ...pool.library] }])[0] as { median: number; p95: number };
  expect(model.median).toBe(pool.expectedMedian);
  expect(model.p95).toBe(pool.expectedP95);
  const rows = pool.library.map((outputBytes) => ({ v: 1, key: "other@other|wasm32-wasip2|release|lib", peakRssBytes: 1, outputBytes, wallMs: 1, cpuMs: 1, remainingMs: 0, atMs: 1 }));
  const history = new Map(Object.entries({ ...vector.histories.warm, "other@other|wasm32-wasip2|release|lib": rows })) as never;
  const bytes = (poolQuantile: number) => componentBatchesV1(vector.pass, vector.graph, history, 1_000_000, { ...vector.footprints, poolQuantile })[0]!.bytes;
  expect(NATIVE_BUILD_DRIVER_POLICY_V1.unitFootprintPoolQuantile).toBe(pool.poolQuantile);
  expect(bytes(pool.poolQuantile)).toBe(615 - 95 + model.median);
  expect(bytes(0.95)).toBe(615 - 95 + model.p95);
  expect(bytes(pool.poolQuantile)).toBeLessThan(bytes(0.95));
});

test("the Rust image may grow past the size it is created at: the in-place grower refuses a target above the elastic maximum, so that maximum must hold the image and its headroom", () => {
  const { minimumBytes, needBytes, maximumBytes } = cachePolicy.elastic.rust;
  expect(maximumBytes).toBeGreaterThanOrEqual(Math.max(minimumBytes, needBytes) + NATIVE_BUILD_DRIVER_POLICY_V1.storageReserveBytes);
  expect(maximumBytes).toBeLessThanOrEqual(cachePolicy.partitions.rust.capacityBytes);
});

test("each distinct write mount bounds the corrected root and host headroom",()=>{
 const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/MountHeadroomCase"});
 for(const row of scenarios.mountHeadroom){
  expect(validate(row)).toBe(true);
  const expected=python([{kind:"mount",...row}])[0];
  expect(mountHeadroomV1(row.rootDevice,row.rootBytes,row.hostBytes,row.mounts)).toBe(row.expected);
  expect(expected).toBe(row.expected);
 }
});

test("write mounts resolve missing leaves and measure each device once",()=>{
 const paths=new Map([["/", "home"],["/root", "home"],["/lane", "lane"],["/lane/build", "lane"]]),reads:string[]=[];
 const result=measureWriteMountsV1("home",["/lane/build/missing","/lane/target","/root/report"],path=>{const dev=paths.get(path);return dev===undefined?undefined:{dev};},path=>{reads.push(path);return 3;});
 expect(result).toEqual([{device:"lane",available:3}]);expect(reads).toEqual(["/lane/build"]);
 expect(()=>measureWriteMountsV1("home",["/missing"],()=>undefined,()=>0)).toThrow("Existing write mount ancestor required");
});
