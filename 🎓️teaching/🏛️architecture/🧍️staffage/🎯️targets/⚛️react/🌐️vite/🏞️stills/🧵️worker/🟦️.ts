/** 🧵️ The thread that draws one still of an asset: its default pose as a solid drawing, a standalone SVG.
 * @see ../🟦️.ts — the plugin that asks and caches */
// #region 🔌️Adapters
import { parentPort } from "node:worker_threads";
// #endregion 🔌️Adapters
import { loadAxonometric, writeSvg } from "../../../../../📦️packages/🟦️typescript/🟦️.ts";
import type { Asset } from "../../../../../🧬️schema/🟦️.ts";
import { depictionOptions, evaluateState, sceneOf } from "../../../🔨️modules/🧮️pipeline/🟦️.ts";

/** 👁️ The viewpoints a still is drawn from. */
export const STILL_VIEWPOINTS = ["elevation", "axonometric"] as const;

/** 🎨️ The views a still is drawn in: the solid drawing of each surface theme. */
export const STILL_VIEWS = ["light-solid", "dark-solid"] as const;

/** 📨️ One still to draw. */
export type StillQuestion = { readonly id: number; readonly text: string; readonly viewpoint: (typeof STILL_VIEWPOINTS)[number]; readonly view: (typeof STILL_VIEWS)[number] };

/** 📬️ The still, or why there is none. */
export type StillAnswer = { readonly id: number; readonly svg: string } | { readonly id: number; readonly error: string };

/** 🏞️ The still of an authored asset text. */
export async function stillOfText({ text, viewpoint, view }: Omit<StillQuestion, "id">): Promise<string> {
  const { asset } = JSON.parse(text) as { asset: Asset };
  if (viewpoint === "axonometric") await loadAxonometric();
  const options = depictionOptions({ view, style: "realistic", viewpoint, scale: { denominator: 100 }, language: "en", transparent: true, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: true } });
  return writeSvg(sceneOf(evaluateState(asset, { kind: "pose", pose: asset.presentation.defaultPose }, options.representation), options));
}

parentPort?.on("message", async ({ id, ...question }: StillQuestion) => {
  try {
    parentPort!.postMessage({ id, svg: await stillOfText(question) } satisfies StillAnswer);
  } catch (error) {
    parentPort!.postMessage({ id, error: error instanceof Error ? error.message : String(error) } satisfies StillAnswer);
  }
});
