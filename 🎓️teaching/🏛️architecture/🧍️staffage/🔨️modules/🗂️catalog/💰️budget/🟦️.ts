/** 💰️ The size budget of the 3D models of an asset, the one source of the catalog check CLI and of the model guard of `🧪️tests/🧊️model-catalog`: the finest authored scale of every mode may hold at most {@link MODEL_BUDGET}.triangles triangles, and the GLB of every pose at most {@link MODEL_BUDGET}.glbBytes bytes.
 *
 * The triangles are those of the multi-scene model tessellated at the quality of each scale; the bytes are those of the GLB the batch export writes (`realistic` style).
 *
 * @see ../🩺️check/🟦️.ts — the CLI that reports the issues
 * @see ../../../🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts — the guard that compares them with the exported files */
import { meshingWithin, scenesOf } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset } from "../../../🧬️schema/🟦️.ts";
import type { JobControl } from "../../🔗️contracts/🟦️.ts";
import { MODEL_TRIANGLES, qualityOf, sceneBudget } from "../../🧊️volume/⏱️job/🟦️.ts";
import { MODES, modelOfAsset } from "../../🧊️volume/🟦️.ts";
import { writeGlb } from "../../📤️export/🧊️glb/🟦️.ts";
import { plannedFiles } from "../../📤️export/🗿️model/🟦️.ts";
import type { Issue } from "../🟦️.ts";

/** 🚨️ The budget of a model: a GLB above 8 MB or a mode above 400 000 triangles at its finest authored scale is an outlier. */
export const MODEL_BUDGET = { glbBytes: 8 * 1024 * 1024, triangles: MODEL_TRIANGLES } as const;

/** 💰️ The limits one judgement holds a model set to, {@link MODEL_BUDGET} unless a caller tightens them. */
export type ModelBudget = { readonly glbBytes: number; readonly triangles: number };

/** 📏️ The triangles of one scene (one mode at one scale) and the bytes of the GLB of one pose. */
export type BudgetMeasure = { readonly scenes: readonly { readonly mode: string; readonly scale: number; readonly triangles: number }[]; readonly glbs: readonly { readonly pose: string; readonly bytes: number }[] };

/** 🔺️ The message of a mode above the triangle budget at its finest scale. */
export const trianglesMessage = (mode: string, scale: number, triangles: number, budget: number = MODEL_BUDGET.triangles) => ({ en: `${triangles} ${mode} triangles at 1:${scale} (budget ${budget})`, de: `${triangles} ${mode}-Dreiecke bei 1:${scale} (Budget ${budget})` });

/** 🗜️ The message of a GLB above the size budget. */
export const glbMessage = (bytes: number, budget: number = MODEL_BUDGET.glbBytes) => ({ en: `GLB of ${(bytes / 1048576).toFixed(1)} MB (budget ${budget / 1048576} MB)`, de: `GLB von ${(bytes / 1048576).toFixed(1)} MB (Budget ${budget / 1048576} MB)` });

/** 📐️ Measures the triangles of every scene and the GLB bytes of every pose, one exported pose (a key pose has no file) at a time so that no more than one GLB is held. */
export async function measureBudget(asset: Asset, control: JobControl = {}): Promise<BudgetMeasure> {
  const document = await modelOfAsset(asset, { style: "realistic", poses: "all", clips: [] });
  const scenes: { mode: string; scale: number; triangles: number }[] = [];
  for (const scene of scenesOf(document)) {
    control.signal?.throwIfAborted();
    const scale = Number(/^s(\d+)-/u.exec(scene.id)![1]);
    const members = new Set(scene.nodes);
    const { triangles } = await meshingWithin(document.solids.filter((solid) => members.has(solid.node)), qualityOf(asset, scale), sceneBudget(scale));
    scenes.push({ mode: scene.tags?.find((tag) => (MODES as readonly string[]).includes(tag)) ?? "?", scale, triangles });
  }
  const glbs: { pose: string; bytes: number }[] = [];
  for (const planned of plannedFiles(asset, { style: "realistic", clips: [], views: [] }).filter((file) => file.kind === "glb")) {
    control.signal?.throwIfAborted();
    glbs.push({ pose: planned.item, bytes: (await writeGlb(asset, { style: "realistic", pose: planned.item }, control)).length });
  }
  return { scenes, glbs };
}

/** 🩺️ The issues of a measure against the budget: a mode above the triangle budget at its finest scale, a pose GLB above the size budget. */
export function budgetIssues(measure: BudgetMeasure, budget: ModelBudget = MODEL_BUDGET): readonly Issue[] {
  const finest = MODES.flatMap((mode) => [measure.scenes.filter((scene) => scene.mode === mode).sort((a, b) => a.scale - b.scale)[0]]).filter((scene) => scene !== undefined);
  return [
    ...finest.filter((scene) => scene.triangles > budget.triangles).map((scene): Issue => ({ path: `volumes.${scene.scale}.${scene.mode}`, code: "budget-triangles", message: trianglesMessage(scene.mode, scene.scale, scene.triangles, budget.triangles), data: { scale: scene.scale, triangles: scene.triangles, budget: budget.triangles } })),
    ...measure.glbs.filter((glb) => glb.bytes > budget.glbBytes).map((glb): Issue => ({ path: `poses.${glb.pose}`, code: "budget-glb", message: glbMessage(glb.bytes, budget.glbBytes), data: { bytes: glb.bytes, budget: budget.glbBytes } })),
  ];
}
