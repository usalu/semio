/** 📏️ Memory per phase of one FBX (clip x scale): `bun 📏️fbx-phases.ts <asset> <clip|first> <scale>` prints rss, footprint and heap after the model, the tessellation and the encoding, with forced collections. */
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { assetPathsFromFiles, readStreamedAsset } = await import(`${S}/🔨️modules/🗂️catalog/📥️files/🟦️.ts`);
const { modelOf, modelOfAsset } = await import(`${S}/🔨️modules/🧊️volume/🟦️.ts`);
const { qualityOf } = await import(`${S}/🔨️modules/🧊️volume/⏱️job/🟦️.ts`);
const { tessellate } = await import(`/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts`);
const { encodeFbxDetailed } = await import(`/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🎬️fbx/🟦️.ts`);
const [id, clipArg, scaleArg] = process.argv.slice(2);
const mb = (n: number) => Math.round(n / 1048576);
const fp = (): number => { const m = /Footprint: ([\d.]+) (KB|MB|GB)/.exec(spawnSync("footprint", ["-p", String(process.pid)], { encoding: "utf8" }).stdout); return m === null ? NaN : Math.round(Number(m[1]) * ({ KB: 1 / 1024, MB: 1, GB: 1024 } as const)[m[2] as "KB"]); };
const row = (label: string) => { (globalThis as any).Bun?.gc(true); const m = process.memoryUsage(); console.log(`${label.padEnd(22)} rss ${mb(m.rss)} fp ${fp()} heap ${mb(m.heapUsed)} ext ${mb(m.external)} maxRSS ${mb(process.resourceUsage().maxRSS * 1024)}`); };
const entry = (await assetPathsFromFiles()).find((e: any) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const clip = clipArg === "first" ? asset.clips[0].id : clipArg;
const scale = Number(scaleArg);
console.log(asset.clips.map((c: any) => `${c.id}`).join(","));
row("start");
const procedural = await modelOf(asset, { scale, view: "light-solid", at: { kind: "clip", clip, timeS: 0 }, poses: [], clips: [clip] });
row("model");
const resolved = await tessellate(procedural, qualityOf(asset, scale));
row("tessellated");
const result = encodeFbxDetailed(resolved, { animation: clip, variant: "light-solid", format: "binary" }, { report() {}, cancelled: () => false });
row(`encoded ${mb(result.bytes.length)} MB`);

let lastK = -1;
if (process.argv.includes("--model")) {
  const document = await modelOfAsset(asset, { at: { kind: "clip", clip, timeS: 0 }, poses: [], clips: [clip] }, { report: (f: number) => { const k = Math.floor(f * 20); if (k !== lastK) { lastK = k; row(`  op ${k * 5} %`); } }, cancelled: () => false });
  row("modelOfAsset");
  const text = JSON.stringify(document);
  row(`json ${mb(text.length)} MB`);
}
