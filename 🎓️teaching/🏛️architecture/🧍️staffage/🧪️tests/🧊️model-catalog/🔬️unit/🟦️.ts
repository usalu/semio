/** 🔬️ The findings of one unit of the model sweep, as the whole-asset sweep always made them; shared by the case and by the proof that a split asset gives the same verdicts as the whole one.
 *
 * @see ../🟦️.ts — the case
 * @see ../🧮️units/🟦️.ts — the units
 */
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect } from "vitest";
import { VIEWS, type View } from "../../../🔨️modules/🔗️contracts/🟦️.ts";
import { type BatchManifest, exportModels, plannedNames } from "../../../🔨️modules/📤️export/📦️batch/🟦️.ts";
import { exportIssues, modelFormats, volumeIssues } from "../../../🔨️modules/🗂️catalog/🧊️volume/🟦️.ts";
import type { ModelDocument } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset } from "../../../🧬️schema/🟦️.ts";
import { auditKeys } from "../🔍️oracles/🔑️keys/🟦️.ts";
import { type Finding, auditFiles, auditGeometry, type Check } from "../🔍️oracles/🟦️.ts";
import { type CaseUnit, planOf } from "../🧮️units/🟦️.ts";
import { workPrefix } from "../💾️disk/🟦️.ts";
import { auditZipSet } from "../🗜️zip-set/🟦️.ts";

const DIRECTORY = process.env.SEMIO_STAFFAGE_MODELS_DIR;
const ASKED = process.env.SEMIO_STAFFAGE_MODEL_VIEWS;
const FBX_VIEWS: readonly View[] = ASKED === "all" ? VIEWS : ASKED === undefined ? ["light-solid", "thermal", "forces"] : (ASKED.split(",") as View[]);

/** 🚧️ The stated limitations: asset id → the check that is excused for an item, with the reason. Empty: every authored asset passes every check. */
export const LIMITATIONS: Readonly<Record<string, readonly { readonly check: Check; readonly item?: string; readonly reason: string }[]>> = {};

const excused = (asset: string, finding: Finding): boolean => (LIMITATIONS[asset] ?? []).some((l) => l.check === finding.check && (l.item === undefined || l.item === finding.item));

/** 🔬️ The findings of one unit, as the whole-asset sweep always made them (empty: green); a group runs only its clips and poses, and `rest` the checks of the asset itself. `catalog` names another catalog folder to export from. */
export async function unitFindings(unit: CaseUnit, asset: Asset, catalog?: string): Promise<string[]> {
  const group = unit.group;
  const own = planOf(asset);
  const clips = group === null ? undefined : group.clips;
  const poses = group === null ? undefined : [...new Set([...group.poses, ...(own.poses.includes(own.defaultPose) ? [own.defaultPose] : [])])];
  const restriction = { ...(clips === undefined ? {} : { clips }), ...(poses === undefined ? {} : { poses }) };
  if (unit.zip) return zipFindings(asset, catalog);
  const out: string[] = [];
  if (unit.rest) {
    out.push(...volumeIssues(asset).map((i) => `volume ${i.code} ${i.path}`), ...exportIssues(asset).map((i) => `exports ${i.code} ${i.path}`));
    for (const format of modelFormats(asset)) if (!asset.exports.includes(format)) out.push(`exports names ${format}`);
    if (asset.clips.length < 1) out.push("no clip");
  }
  const geometry = unit.rest ? await auditGeometry(asset) : { findings: [] as Finding[] };
  const directory = DIRECTORY ?? mkdtempSync(join(tmpdir(), workPrefix()));
  try {
    if (DIRECTORY === undefined) await exportModels({ style: "realistic", out: directory, assets: [asset.id], views: FBX_VIEWS, ...(catalog === undefined ? {} : { catalog }), ...restriction });
    const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
    const have = new Set(manifest.files.filter((f) => f.asset === asset.id && f.kind === "fbx").map((f) => f.view));
    const planned = plannedNames(asset, { style: "realistic", views: DIRECTORY === undefined ? FBX_VIEWS : VIEWS.filter((v) => have.has(v)), ...restriction });
    const keyed: Finding[] = [];
    for (const row of manifest.files.filter((f) => f.asset === asset.id && f.kind === "model" && f.subject === "clip" && (clips === undefined || clips.includes(f.item as string)))) {
      const document = JSON.parse(readFileSync(join(directory, row.file), "utf8")) as ModelDocument;
      keyed.push(...auditKeys(asset, row.item as string, document).findings);
    }
    const files = await auditFiles(asset, manifest.files, (file) => viewOf(join(directory, file)), planned);
    out.push(...[...geometry.findings, ...files.findings, ...keyed].filter((f) => !excused(asset.id, f)).map((f) => `${f.check} ${f.item}: ${f.message}`));
    if (!files.bounds.ok) out.push(`presentation pose ${files.bounds.pose} misses the dimensions`);
    if (files.poses.length !== planned.filter((p) => p.kind === "glb").length) out.push(`${files.poses.length} pose files read, ${planned.filter((p) => p.kind === "glb").length} planned`);
    const clipsRead = new Set(files.clips.map((c) => c.id)).size, clipsPlanned = new Set(planned.filter((p) => p.kind === "model" && p.subject === "clip").map((p) => p.item)).size;
    if (clipsRead !== clipsPlanned) out.push(`${clipsRead} clips read, ${clipsPlanned} planned`);
  } finally {
    if (DIRECTORY === undefined) rmSync(directory, { recursive: true, force: true });
  }
  return out;
}

/** 👁️ The bytes of a file as a view of the one buffer read (no second copy: a ZIP of 800 MB held twice was the peak of the largest assets). */
const viewOf = (path: string): Uint8Array => {
  const buffer = readFileSync(path);
  return new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength);
};

/** 🗜️ The findings of the complete file set of a split asset: every file made, the one ZIP checked against the files and the manifest without parsing a file. */
async function zipFindings(asset: Asset, catalog?: string): Promise<string[]> {
  const directory = DIRECTORY ?? mkdtempSync(join(tmpdir(), workPrefix()));
  try {
    if (DIRECTORY === undefined) await exportModels({ style: "realistic", out: directory, assets: [asset.id], views: FBX_VIEWS, ...(catalog === undefined ? {} : { catalog }), consumed: true });
    const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
    const have = new Set(manifest.files.filter((f) => f.asset === asset.id && f.kind === "fbx").map((f) => f.view));
    const planned = plannedNames(asset, { style: "realistic", views: DIRECTORY === undefined ? FBX_VIEWS : VIEWS.filter((v) => have.has(v)) });
    return auditZipSet(asset, manifest.files, (file) => (existsSync(join(directory, file)) ? viewOf(join(directory, file)) : undefined), planned).filter((f) => !excused(asset.id, f)).map((f) => `${f.check} ${f.item}: ${f.message}`);
  } finally {
    if (DIRECTORY === undefined) rmSync(directory, { recursive: true, force: true });
  }
}

/** ✅️ Expects a unit without findings. */
export async function checkUnit(unit: CaseUnit, asset: Asset): Promise<void> {
  expect(await unitFindings(unit, asset), unit.id).toEqual([]);
}

