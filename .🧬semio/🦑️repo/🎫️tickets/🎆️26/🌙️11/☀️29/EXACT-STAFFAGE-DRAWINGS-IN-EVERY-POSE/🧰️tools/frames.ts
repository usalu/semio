/** ⏱️ What a drawing costs per frame: frames.ts <id | file.json>… [--frames 6] evaluates, per authored scale, the presentation pose (first build and again) and `frames` instants of the presentation clip, and prints the milliseconds per evaluation of the side elevation alone (`evaluateDrawing`) and of the three views. */
import { parseArgs } from "node:util";
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate, evaluateDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { frames: { type: "string" } } });
const frames = Number(values.frames ?? 6);
for (const target of positionals) {
  const asset = readDoc(target).doc.asset;
  for (const scale of [50, 100, 200, 500]) {
    if (asset.representations[String(scale)]?.status !== "authored") continue;
    const selector = { kind: "scale", scale: { denominator: scale } } as never;
    const time = (run: () => unknown): number => { const start = performance.now(); run(); return performance.now() - start; };
    const pose = { kind: "pose", pose: asset.presentation.defaultPose } as never;
    const first = time(() => evaluate(asset, pose, selector));
    const again = time(() => evaluate(asset, pose, selector));
    const clip = asset.clips.find((c: { id: string }) => c.id === asset.presentation.defaultClip);
    let [side, three] = [0, 0];
    for (let i = 0; i < frames; i++) side += time(() => evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS: (clip.durationS * (i + 0.5)) / frames } as never, selector).shapes.elevation);
    for (let i = 0; i < frames; i++) three += time(() => evaluate(asset, { kind: "clip", clip: clip.id, timeS: (clip.durationS * (i + 0.25)) / frames } as never, selector));
    console.log(`FRAMES ${asset.id} 1:${scale}: presentation pose ${first.toFixed(0)} ms, again ${again.toFixed(0)} ms; clip ${clip.id}: side elevation ${(side / frames).toFixed(0)} ms per frame, three views ${(three / frames).toFixed(0)} ms per frame`);
  }
}
