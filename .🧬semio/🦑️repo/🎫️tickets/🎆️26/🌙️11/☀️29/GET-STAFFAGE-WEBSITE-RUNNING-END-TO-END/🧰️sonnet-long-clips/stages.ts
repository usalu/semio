/** 📏️ Where the memory of exporting one long clip goes, each stage on its own: bun stages.ts <asset> <clip> <clipFps> [stage…]  stages: states thermal frames channels json parse ajv validate fbx. Every line: heap and external memory after a full gc with the stage's result still alive, the rss, the growth against the line before, and the peak rss the stage saw. */
import { heapStats } from "bun:jsc";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluateDrawing } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermalAt, thermalSession } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
import { frameTimes } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🎞️clips/🟦️.ts";
import { modelOf, modelOfAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { writeFbxDetailed } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeModel } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts";
import { validateModel } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const [id, clipId, fpsText, ...wanted] = process.argv.slice(2);
const clipFps = Number(fpsText);
const stages = new Set(wanted);
const { asset } = await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === id)!);
const clip = asset.clips.find((c) => c.id === clipId)!;
const times = frameTimes(clip, clipFps);
const mb = (n: number): number => Math.round(n / 1e5) / 10;
let peak = 0;
const timer = setInterval(() => { peak = Math.max(peak, process.memoryUsage().rss); }, 50);
let last = 0;
const line = async (stage: string, ms: number, keep: unknown, extra: Record<string, unknown> = {}): Promise<void> => {
  Bun.gc(true);
  await new Promise((r) => setTimeout(r, 20));
  const h = heapStats();
  const total = h.heapSize + h.extraMemorySize;
  const rss = process.memoryUsage().rss;
  peak = Math.max(peak, rss);
  console.log(JSON.stringify({ asset: id, clip: clipId, frames: times.length, stage, ms: Math.round(ms), liveMB: mb(total), growthMB: mb(total - last), perFrameKB: Math.round((total - last) / times.length / 100) / 10, rssMB: mb(rss), stagePeakRssMB: mb(peak), ...extra }));
  last = total;
  peak = rss;
  void keep;
};
await line("baseline", 0, null);
const query = (timeS: number) => ({ kind: "clip" as const, clip: clipId, timeS });
let states: unknown[] = [];
if (stages.has("states")) {
  const t = performance.now();
  states = times.map((timeS) => evaluateDrawing(asset, query(timeS)));
  await line("states", performance.now() - t, states);
  if (stages.has("thermal")) {
    const session = thermalSession();
    const t2 = performance.now();
    const thermals = times.map((timeS) => solveThermalAt(asset, query(timeS), undefined, { session }));
    await line("thermal", performance.now() - t2, thermals);
  }
  states = [];
}
let text = "";
let document: unknown;
if (stages.has("json")) {
  const t = performance.now();
  document = await modelOfAsset(asset, { style: "realistic", poses: [], clips: [clipId], clipFps });
  await line("document", performance.now() - t, document);
  const t2 = performance.now();
  text = `${JSON.stringify(document)}\n`;
  await line("stringify", performance.now() - t2, text, { textMB: mb(text.length) });
  document = undefined;
}
if (stages.has("parse")) {
  if (text === "") text = await writeModel(asset, { style: "realistic", clip: clipId, clipFps });
  const t = performance.now();
  const parsed = JSON.parse(text);
  await line("parse", performance.now() - t, parsed, { textMB: mb(text.length) });
  if (stages.has("validate")) {
    const t2 = performance.now();
    const issues = validateModel(parsed);
    await line("validateModel", performance.now() - t2, issues, { issues: issues.length });
  }
  if (stages.has("ajv")) {
    const t2 = performance.now();
    const validator = new Ajv({ strict: false, allErrors: true }).compile(JSON.parse(readFileSync(new URL("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json", import.meta.url), "utf8")));
    const ok = validator(parsed);
    await line("ajv", performance.now() - t2, validator, { ok });
  }
}
for (const view of ["light-solid", "thermal", "forces"] as const) {
  if (!stages.has(`model:${view}`)) continue;
  const t = performance.now();
  const procedural = await modelOf(asset, { style: "realistic", scale: 100, view, at: { kind: "clip", clip: clipId, timeS: 0 }, poses: [], clips: [clipId], clipFps });
  await line(`modelOf:${view}`, performance.now() - t, procedural);
}
if (stages.has("fbx")) {
  const t2 = performance.now();
  const fbx = await writeFbxDetailed(asset, { style: "realistic", clip: clipId, scale: 100, view: "light-solid", clipFps });
  await line("fbxWhole", performance.now() - t2, fbx.bytes, { fbxMB: mb(fbx.bytes.length) });
}
clearInterval(timer);
process.exit(0);
