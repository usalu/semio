/** 🧊️ The catalog-wide guard of the 3D models: every asset exports a complete, valid model set at every authored scale and in every mode, checked by independent oracles.
 *
 * Per authored asset: a volume without findings, the 3D formats offered in `exports`, the procedural multi-scene model valid, every scene tessellated at the quality of its scale without non-finite or degenerate triangles and watertight where its solid kind is closed, triangle budgets that fall with the scale in every mode, then the files of the batch export read back: a Khronos-valid GLB per pose with one glTF scene per scale and mode that three and glTF-Transform both read, an FBX per clip, authored scale and checked view that three's `FBXLoader` and assimp both load with every rig bone and whose triangles equal those of its GLB scene, every model JSON valid against `semio.model/v1` with Ajv and holding the same scenes, the extent of every scale's body scene against `dimensions`, and the ZIP with unique members equal to the files.
 * Every catalog asset must provide four scale-specific volumes; a print refusal still permits a digital scene. The report records the scales actually shipped.
 * `SEMIO_STAFFAGE_MODELS_DIR` names an existing batch output (`📤️dist/🧊️models` after `export-models`) whose files are checked instead of exporting each asset again; `SEMIO_STAFFAGE_MODEL_ASSETS` (comma-separated ids) narrows the run; `SEMIO_STAFFAGE_MODEL_VIEWS` (comma-separated views or `all`) names the FBX views of the in-process export, default one view per mode (`light-solid`, `thermal`, `forces`).
 * A limitation of an asset is stated in `LIMITATIONS` in `./🔬️unit/🟦️.ts` with its reason; nothing else is excused.
 *
 * @see ./🥒️.feature — the guard scenarios
 * @see ../🧊️model-catalog-shard-1/🥒️.feature — the asset sweep, cut into units of work and packed over as many cases as the estimated seconds need
 * @see ./🧮️units/🟦️.ts — the units, the estimate and the one check a split weakens
 * @see ./📒️ledger/🟦️.ts — the resumable record of a sweep (`SEMIO_STAFFAGE_MODEL_LEDGER`)
 * @see ../../🧫️fixtures/🧊️model-catalog-budget/🔣️.json — the coefficients and the unsettled assets
 * @see ../../🧫️fixtures/🧊️model-catalog-plan/🔣️.json — the plan of the catalog the units are cut from
 * @see ./🔍️oracles/🟦️.ts — the checks
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { type Check as Named, claimed, judge } from "../🧰️support/✅️judge/🟦️.ts";
import { packCoverageChecks, packUnitsStaged } from "../🧰️support/🧩️shards/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { authoredScales } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { SCALE_DENOMINATORS } from "../../🧬️schema/🟦️.ts";
import budget from "../../🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import measured from "../../🧫️fixtures/🧊️model-catalog-measured/🔣️.json" with { type: "json" };
import plan from "../../🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import { shardFiles } from "./🏭️folders/🟦️.ts";
import { appendLedger, closureOf, digestOf, filesUnder, readLedger, rememberDigest, reuse } from "./📒️ledger/🟦️.ts";
import { type CaseUnit, type PlanAsset, peakMegabytes, planOf, stagesOf, unitsOf } from "./🧮️units/🟦️.ts";
import { auditKeys } from "./🔍️oracles/🔑️keys/🟦️.ts";
import { BUDGET, auditGeometry } from "./🔍️oracles/🟦️.ts";
import { budgetIssues, measureBudget } from "../../🔨️modules/🗂️catalog/💰️budget/🟦️.ts";
import { type BatchManifest, exportModels } from "../../🔨️modules/📤️export/📦️batch/🟦️.ts";
import type { ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { assimpIsolated, assimpRead } from "./🔍️oracles/🔭️assimp/🟦️.ts";
import { ResourceFault, clearStale, reserve, workPrefix, ensureRoom, isResourceFault } from "./💾️disk/🟦️.ts";
import { checkUnit } from "./🔬️unit/🟦️.ts";
import { auditZipSet } from "./🗜️zip-set/🟦️.ts";
import { writeZip } from "../../🔨️modules/📤️export/🗜️zip/🟦️.ts";
import { writeZipFile } from "../../🔨️modules/📤️export/🗜️zip/💾️file/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";

const ONLY = process.env.SEMIO_STAFFAGE_MODEL_ASSETS?.split(",").filter((id) => id.length > 0);
const REPORT = process.env.SEMIO_STAFFAGE_MODEL_REPORT;


const entries = await assetPathsFromFiles();
const selected = entries.filter((e) => ONLY === undefined || ONLY.includes(e.folder));

const gc = (): void => (globalThis as { Bun?: { gc(force: boolean): void } }).Bun?.gc(true);

const findChecks: Named[] = [["finds every asset of the catalog, each once", () => {
  expect(new Set(entries.map((e) => e.folder)).size).toBe(entries.length);
  expect(entries.length).toBeGreaterThanOrEqual(152);
}]];

const scaleChecks: Named[] = [["ships all four digital scales for every selected asset", async () => {
  const report = [];
  for (const entry of selected) {
    const { asset } = await readStreamedAsset(entry);
    const scales = authoredScales(asset.volumes);
    expect(scales, asset.id).toEqual([...SCALE_DENOMINATORS].sort((a, b) => a - b));
    report.push({ id: asset.id, scales });
  }
  if (REPORT !== undefined) writeFileSync(REPORT, JSON.stringify({ authored: report }, null, 1) + "\n");
}]];

const LEDGER = process.env.SEMIO_STAFFAGE_MODEL_LEDGER;
const sha256 = (text: string | Uint8Array): string => createHash("sha256").update(text).digest("hex");
const HERE = (name: string): string => fileURLToPath(new URL(`./${name}`, import.meta.url));
const ROOT = fileURLToPath(new URL("../../../../../", import.meta.url)).replace(/\/$/u, "");
const REFERENCES = ["three", "fflate", "ajv", "@gltf-transform/core", "@gltf-transform/extensions", "gltf-validator", "assimpjs"];
const CHECKING = ["🔍️oracles", "🔬️unit", "🧮️units", "💾️disk"].map(HERE);
const SHAPE = (zip: boolean): string[] => [...CHECKING, ...(zip ? [HERE("🗜️zip-set")] : [])];
const outsideChecker = (file: string): boolean => !file.startsWith(fileURLToPath(new URL("..", import.meta.url)));
/** 🔏️ The two digests a verdict depends on: the `library` (every file the exporting and checking code imports, in any folder, apart from the checking code and the case itself, with the environments and print profiles of the catalog) and the `checker` (every file of the checking folders: oracles with the assimp reader, unit, units, disk, and for a zip unit the zip-set; and the versions of the reference packages). */
const digestsOf = (zip: boolean): { readonly library: string; readonly checker: string } => {
  const catalog = fileURLToPath(new URL("../../🗂️catalog", import.meta.url));
  const library = digestOf(ROOT, HERE("🟦️.ts"), closureOf(SHAPE(zip).flatMap(filesUnder).filter((f) => f.endsWith(".ts"))).filter(outsideChecker), [join(catalog, "🌤️environments"), join(catalog, "🖨️print-profiles")], []);
  const checker = digestOf(ROOT, HERE("🟦️.ts"), [], SHAPE(zip), REFERENCES);
  if (LEDGER !== undefined) {
    rememberDigest(LEDGER, library.digest, library.parts);
    rememberDigest(LEDGER, checker.digest, checker.parts);
  }
  return { library: library.digest, checker: checker.digest };
};
const PLAN = plan.assets as unknown as Record<string, PlanAsset>;
const byFolder = new Map(entries.map((e) => [e.folder, e]));

/** ⚖️ One unit of the sweep: the whole asset, or one group of clips and poses of a split asset (plus the default pose as the reference of the comparisons across files); the first group of a split asset also runs the shared checks. With a ledger, an unchanged green unit is not run again. */
const unitCheck = (unit: CaseUnit): Named => [`${unit.id} offers the 3D formats, has a valid volume at every authored scale, valid watertight finite scenes with falling budgets, and a valid file set in every pose, clip, scale and mode`, async () => {
  const started = performance.now();
  const entry = byFolder.get(unit.asset)!;
  const streamed = await readStreamedAsset(entry);
  const now = LEDGER === undefined ? undefined : { assetSha256: sha256(streamed.text), work: sha256(JSON.stringify([unit.group, unit.rest, unit.zip])), ...digestsOf(unit.zip) };
  if (LEDGER !== undefined && now !== undefined) {
    const verdict = reuse(readLedger(LEDGER).get(unit.id), now);
    if (verdict.reuse) return;
    if (verdict.why !== "never run") console.log(`[ledger] ${unit.id}: running again, ${verdict.why}`);
  }
  const record = (verdict: "green" | "red" | "not-run", message?: string): void => {
    if (LEDGER !== undefined && now !== undefined) appendLedger(LEDGER, { unit: unit.id, asset: unit.asset, ...now, verdict, seconds: Math.round((performance.now() - started) / 100) / 10, at: new Date().toISOString(), route: process.env.SEMIO_STAFFAGE_MODEL_ROUTE ?? "test-file", ...(message === undefined ? {} : { message: message.slice(0, 1500) }) });
  };
  let release = (): void => {};
  console.log(`[unit] ${unit.id} start`);
  try {
    clearStale();
    const needed = peakMegabytes(unit, PLAN[unit.asset]!, budget) * 1e6;
    ensureRoom(unit.id, needed);
    release = reserve(needed);
    await checkUnit(unit, streamed.asset);
    const after = digestsOf(unit.zip);
    if (now !== undefined && (after.library !== now.library || after.checker !== now.checker)) throw new ResourceFault(`${unit.id}: the code it depends on changed while it ran (library ${now.library.slice(0, 12)} to ${after.library.slice(0, 12)}, checking code ${now.checker.slice(0, 12)} to ${after.checker.slice(0, 12)}): no verdict, repeat the unit`);
    record("green");
    console.log(`[unit] ${unit.id} green ${Math.round(performance.now() - started) / 1000} s`);
  } catch (error) {
    const fault = isResourceFault(error);
    record(fault ? "not-run" : "red", String((error as Error).message));
    console.log(`[unit] ${unit.id} ${fault ? "not-run" : "red"}`);
    throw error;
  } finally {
    release();
    gc();
  }
}];

const unitList: CaseUnit[] = unitsOf(PLAN, budget);
const unsettled = new Set(budget.unsettled);
const SHARDS = packUnitsStaged(stagesOf(unitList, unsettled), budget);
const TESTS = fileURLToPath(new URL("..", import.meta.url));

const budgetChecks: Named[] = [["measures with the check CLI the triangles of every scene and the GLB bytes of every pose as the guard reads them from the audit and from the exported files, and reports the budget with the thresholds and keyed messages of the guard", async () => {
  const { asset } = await readStreamedAsset(byFolder.get("used-washbasin-vanity")!);
  const measure = await measureBudget(asset);
  const audited = (await auditGeometry(asset)).facts.scenes;
  expect(measure.scenes.map((s) => [s.mode, s.scale, s.triangles]).sort()).toEqual(audited.map((s) => [s.mode, s.scale, s.triangles]).sort());
  const directory = mkdtempSync(join(tmpdir(), workPrefix()));
  try {
    await exportModels({ style: "realistic", out: directory, assets: [asset.id], views: ["light-solid"], clips: [], poses: asset.poses.map((p) => p.id) });
    const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
    const exported = manifest.files.filter((f) => f.kind === "glb").map((f) => [f.item, f.bytes] as const).sort();
    expect(measure.glbs.map((g) => [g.pose, g.bytes] as const).sort()).toEqual(exported);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
  expect(budgetIssues(measure)).toEqual([]);
  const largest = measure.glbs.reduce((a, b) => (b.bytes > a.bytes ? b : a));
  const finest = measure.scenes.filter((s) => s.mode === "body").sort((a, b) => a.scale - b.scale)[0]!;
  const tight = { glbBytes: largest.bytes - 1, triangles: finest.triangles - 1 };
  const issues = budgetIssues(measure, tight);
  expect(issues.map((i) => i.code).sort()).toEqual(["budget-glb", ...measure.scenes.filter((s) => s.scale === Math.min(...measure.scenes.filter((o) => o.mode === s.mode).map((o) => o.scale)) && s.triangles > tight.triangles).map(() => "budget-triangles")].sort());
  expect(issues.find((i) => i.code === "budget-glb")!.message).toEqual({ en: `GLB of ${(largest.bytes / 1048576).toFixed(1)} MB (budget ${tight.glbBytes / 1048576} MB)`, de: `GLB von ${(largest.bytes / 1048576).toFixed(1)} MB (Budget ${tight.glbBytes / 1048576} MB)` });
  expect(issues.find((i) => i.code === "budget-triangles")!.message.de).toContain("Dreiecke");
  expect(BUDGET).toEqual({ glbBytes: 8 * 1024 * 1024, triangles: 400_000 });
}]];

const planChecks: Named[] = [
  ["lists in the plan exactly the assets of the catalog, with the poses, clips and frame counts of the assets", async () => {
    expect(Object.keys(plan.assets).sort()).toEqual(entries.map((e) => e.folder).sort());
    for (const entry of entries) expect(planOf((await readStreamedAsset(entry)).asset), `${entry.folder}: regenerate the plan with bun 🧮️units/🟦️.ts`).toEqual((PLAN)[entry.folder]);
  }],
  ["puts every asset, every clip and every pose of the plan in exactly one unit, and every unit in exactly one shard", () => {
    for (const [id, own] of Object.entries(PLAN)) {
      const mine = unitList.filter((u) => u.asset === id);
      expect(mine.length, `${id} has a unit`).toBeGreaterThanOrEqual(1);
      if (mine.some((u) => u.group === null && !u.zip)) {
        expect(mine.length, `${id} whole or split, not both, and a whole asset has no zip unit`).toBe(1);
        continue;
      }
      expect(mine.filter((u) => !u.zip).flatMap((u) => u.group!.clips).sort(), `${id} clips`).toEqual(own.clips.map(([c]) => c).sort());
      expect(mine.filter((u) => !u.zip).flatMap((u) => u.group!.poses).sort(), `${id} poses`).toEqual([...own.poses].sort());
      expect(mine.filter((u) => u.rest).length, `${id} runs its shared checks once`).toBe(1);
      expect(mine.filter((u) => u.zip).length, `${id} has one unit that makes the complete set and checks its one ZIP`).toBe(1);
    }
    expect(SHARDS.flat().sort()).toEqual(unitList.map((u) => u.id).sort());
  }],
  ["estimates the disk of a unit at or above the measured export of every measured asset, and the longest clip of the catalog inside the sandbox", () => {
    const whole = (id: string): number => peakMegabytes({ id, asset: id, seconds: 0, group: null, rest: true, zip: false }, PLAN[id]!, budget);
    for (const [id, megabytes] of Object.entries(measured.assets)) expect(whole(id), `${id} measured ${megabytes} MB`).toBeGreaterThanOrEqual(megabytes);
    expect(whole("vacuum-cleaner"), "vacuum-cleaner keys 1500 s sparsely and needs no more than the sandbox").toBeLessThan(measured.sandboxMegabytes);
  }],
  ["puts the unsettled assets in the last shards", () => {
    const unsettledShard = SHARDS.map((ids) => ids.some((id) => unsettled.has(unitList.find((u) => u.id === id)!.asset)));
    const first = unsettledShard.indexOf(true);
    if (first >= 0) for (const [index, ids] of SHARDS.entries()) if (index >= first) expect(ids.every((id) => unsettled.has(unitList.find((u) => u.id === id)!.asset)), `shard ${index + 1} follows an unsettled shard and holds only unsettled units`).toBe(true);
  }],
  ["finds a wrong member, a missing member and a wrong checksum in the ZIP of a set, and nothing in a sound set", () => {
    const text = (value: string): Uint8Array => new TextEncoder().encode(value);
    const files = { "glb/a.glb": text("glb"), "fbx/b.fbx": text("fbx"), "model/c.json": text("json") };
    const row = (name: string, bytes: Uint8Array, sha256: string) => ({ asset: "x", subject: "clip" as const, item: name, scale: null, view: "all", kind: "glb" as const, file: `x/${name}`, bytes: bytes.length, sha256, triangles: null });
    const sha = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");
    const members = (which: Record<string, Uint8Array>) => writeZip(Object.entries(which).map(([name, bytes]) => ({ name, bytes })), "x");
    const planned = [{ kind: "glb", name: "a.glb" }, { kind: "fbx", name: "b.fbx" }, { kind: "model", name: "c.json" }, { kind: "zip", name: "x.zip" }];
    const audit = (zip: Uint8Array, wrongSha = false) => {
      const stored: Record<string, Uint8Array> = { "x/a.glb": files["glb/a.glb"]!, "x/b.fbx": files["fbx/b.fbx"]!, "x/c.json": files["model/c.json"]!, "x/x.zip": zip };
      const rows = Object.entries(stored).map(([file, bytes]) => row(file.slice(2), bytes, wrongSha && file === "x/b.fbx" ? "0".repeat(64) : sha(bytes)));
      return auditZipSet({ id: "x" } as Asset, rows, (file) => stored[file]!, planned).map((f) => f.message);
    };
    expect(audit(members(files))).toEqual([]);
    expect(audit(members({ ...files, "fbx/b.fbx": text("fbX") })).join("|")).toContain("zip member differs from its file");
    expect(audit(members({ "glb/a.glb": files["glb/a.glb"]!, "model/c.json": files["model/c.json"]! })).join("|")).toContain("members differ");
    expect(audit(members(files), true).join("|")).toContain("does not hash to the manifest");
  }],
  ["streams the same ZIP bytes as the in-memory writer, with their length and sha-256", async () => {
    const entries = [{ name: "glb/a.glb", bytes: new TextEncoder().encode("glb") }, { name: "fbx/b.fbx", bytes: new Uint8Array(70_000).map((_, i) => i % 251) }, { name: "model/c.json", bytes: new Uint8Array(0) }];
    const directory = mkdtempSync(join(tmpdir(), "staffage-zip-"));
    try {
      const streamed = await writeZipFile(join(directory, "x.zip"), (async function* () { yield* entries; })(), "x 3D models");
      const whole = writeZip(entries, "x 3D models");
      expect(new Uint8Array(readFileSync(join(directory, "x.zip")))).toEqual(whole);
      expect(streamed).toEqual({ bytes: whole.length, sha256: sha256(whole) });
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }],
  ["refuses a unit before it starts when the free space cannot hold it, records machine faults apart from findings, and clears only the work directories of dead processes", () => {
    expect(() => ensureRoom("u", 600e6, "/x", () => 100e6)).toThrow(ResourceFault);
    expect(() => ensureRoom("u", 600e6, "/x", () => 100e6)).toThrow(/needs about 600 MB .* 100 MB are free/u);
    expect(() => ensureRoom("u", 100e6, "/x", () => 600e6)).not.toThrow();
    for (const fault of [Object.assign(new Error("write"), { code: "ENOSPC" }), new Error("ENOSPC: no space left on device, write"), Object.assign(new Error("x"), { name: "TimeoutError" }), new ResourceFault("x")]) expect(isResourceFault(fault), String(fault)).toBe(true);
    for (const finding of [new Error("volume bounds"), new Error("3 units red")]) expect(isResourceFault(finding), String(finding)).toBe(false);
    const root = mkdtempSync(join(tmpdir(), "staffage-clear-"));
    try {
      const names = { dead: `${workPrefix(1001)}a`, live: `${workPrefix(1002)}b`, young: `${workPrefix(1001)}c`, other: "other-old" };
      for (const name of Object.values(names)) {
        mkdirSync(join(root, name));
        writeFileSync(join(root, name, "f"), "1234");
      }
      const old = new Date(Date.now() - 2 * 3_600_000);
      for (const name of [names.dead, names.live, names.other]) utimesSync(join(root, name), old, old);
      expect(clearStale(60_000, root, Date.now(), (pid) => pid === 1002)).toBe(4);
      expect(Object.values(names).map((name) => existsSync(join(root, name)))).toEqual([false, true, true, true]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }],
  ["finds a key the reduction dropped, a shifted key value and a wrong time, by evaluating a real clip document at every original frame, and nothing in the sound document", async () => {
    const entry = byFolder.get("used-washbasin-vanity")!;
    const { asset } = await readStreamedAsset(entry);
    const clipId = asset.clips[0]!.id;
    const directory = mkdtempSync(join(tmpdir(), workPrefix()));
    try {
      await exportModels({ style: "realistic", out: directory, assets: [asset.id], views: ["light-solid"], scales: [100], clips: [clipId], poses: [] });
      const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
      const row = manifest.files.find((f) => f.kind === "model" && f.subject === "clip" && f.item === clipId)!;
      const text = readFileSync(join(directory, row.file), "utf8");
      const sound = auditKeys(asset, clipId, JSON.parse(text) as ModelDocument);
      expect(sound.findings, "sound document").toEqual([]);
      expect(sound.frames).toBeGreaterThan(1);
      const moved = JSON.parse(text) as ModelDocument;
      const track = moved.animations.find((a) => a.id === clipId)!.tracks.find((t) => "node" in t.target && t.target.path === "translation" && t.keys.length > 1) ?? moved.animations.find((a) => a.id === clipId)!.tracks[0]!;
      (track.values as number[])[0]! += 1e-6;
      expect(auditKeys(asset, clipId, moved).findings.map((f) => f.check), "a shifted key value").toContain("keys");
      const timed = JSON.parse(text) as ModelDocument;
      const animation = timed.animations.find((a) => a.id === clipId)!;
      (animation.times as number[])[animation.times.length - 1] = (animation.times[animation.times.length - 1] ?? 0) + 0.5;
      expect(auditKeys(asset, clipId, timed).findings.length, "a wrong last time").toBeGreaterThan(0);
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }],
  ["reads a file with assimp in a child process to the same facts as in this process, for a file assimp refuses and for an empty one", async () => {
    for (const bytes of [new TextEncoder().encode("not an fbx file"), new Uint8Array(0)]) expect(await assimpIsolated(bytes, ["a"]), `${bytes.length} bytes`).toEqual(await assimpRead(bytes, ["a"]));
  }],
  ["has shard case folders that are exactly the files of the one shared definition, one folder per shard", () => {
    for (const n of SHARDS.keys()) for (const [file, text] of Object.entries(shardFiles(n + 1))) expect(readFileSync(join(TESTS, `🧊️model-catalog-shard-${n + 1}`, file), "utf8"), `shard ${n + 1} ${file}`).toBe(text);
  }],
  ["estimates every unit with the fitted coefficients, under the long budget of a case", () => {
    for (const k of ["baseSeconds", "perClipSeconds", "perKiloBoneFrameSeconds", "perPoseSeconds", "targetSeconds", "budgetSeconds"] as const) expect(budget[k], k).toBeGreaterThanOrEqual(0);
    expect(budget.targetSeconds).toBeLessThan(budget.budgetSeconds);
  }],
];
const shardChecks: Named[] = [...planChecks, ...packCoverageChecks({ units: unitList, shards: SHARDS, budget, tests: TESTS, prefix: "🧊️model-catalog-shard-" })];

/** 🧩️ The scenarios of the asset sweep of shard `index` (from 0) of the derived {@link SHARDS}: the units of the shard (restricted to the selected assets), packed by estimated work, so the shards together check every asset, clip and pose once and every shard fits the budget of its own case. */
export const shardScenarios = (index: number) => {
  const mine = new Set(SHARDS[index] ?? []);
  const unitChecks = unitList.filter((u) => mine.has(u.id) && selected.some((e) => e.folder === u.asset)).map(unitCheck);
  const sweep = async () => {
    const verdict = await judge(unitChecks);
    if (verdict.failures.length > 0) throw new Error(`${verdict.failures.length} of ${verdict.ran.length} units red:\n${verdict.failures.join("\n")}`);
    return { projection: verdict };
  };
  return { "asset-model-sets": { subject: () => ({ projection: claimed(unitChecks) }), oracle: sweep } };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "guard-finds-every-asset": { subject: () => ({ projection: claimed(findChecks) }), oracle: async () => ({ projection: await judge(findChecks) }) },
    "shards-cover-every-asset-once": { subject: () => ({ projection: claimed(shardChecks) }), oracle: async () => ({ projection: await judge(shardChecks) }) },
    "check-cli-reports-the-model-budget": { subject: () => ({ projection: claimed(budgetChecks) }), oracle: async () => ({ projection: await judge(budgetChecks) }) },
    "four-scales-per-asset": { subject: () => ({ projection: claimed(scaleChecks) }), oracle: async () => ({ projection: await judge(scaleChecks) }) },
  },
});
