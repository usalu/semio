/** 📏️ Memory after every file of the batch export of one asset, with a forced collection: `bun 📏️per-file.ts <asset> [kinds]` writes the planned files one after the other and prints heap, footprint and the peak. */
import { spawnSync } from "node:child_process";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { assetPathsFromFiles, readStreamedAsset } = await import(`${S}/🔨️modules/🗂️catalog/📥️files/🟦️.ts`);
const { plannedFiles, writeModel } = await import(`${S}/🔨️modules/📤️export/🗿️model/🟦️.ts`);
const { writeGlbDetailed } = await import(`${S}/🔨️modules/📤️export/🧊️glb/🟦️.ts`);
const { writeFbxViews } = await import(`${S}/🔨️modules/📤️export/🎬️fbx/🟦️.ts`);
const entry = (await assetPathsFromFiles()).find((e: any) => e.folder === process.argv[2])!;
const kinds = (process.argv[3] ?? "glb,model,fbx").split(",");
const { asset } = await readStreamedAsset(entry);
const mb = (n: number) => Math.round(n / 1048576);
const fp = (): number => { const m = /Footprint: ([\d.]+) (KB|MB|GB)/.exec(spawnSync("footprint", ["-p", String(process.pid)], { encoding: "utf8" }).stdout); return m === null ? NaN : Math.round(Number(m[1]) * ({ KB: 1 / 1024, MB: 1, GB: 1024 } as const)[m[2] as "KB"]); };
const row = (label: string, ms: number) => { (globalThis as any).Bun?.gc(true); const m = process.memoryUsage(); console.log(`${label.padEnd(44)} ${String(ms).padStart(6)} ms rss ${mb(m.rss)} fp ${fp()} heap ${mb(m.heapUsed)} maxRSS ${mb(process.resourceUsage().maxRSS * 1024)}`); };
row("start", 0);
const seen = new Set<string>();
for (const planned of plannedFiles(asset)) {
  if (!kinds.includes(planned.kind)) continue;
  const key = planned.kind === "fbx" ? `${planned.item}|${planned.scale}|${planned.view}` : planned.name;
  if (seen.has(key)) continue;
  seen.add(key);
  const t = Date.now();
  if (planned.kind === "glb") await writeGlbDetailed(asset, { pose: planned.item });
  else if (planned.kind === "model") await writeModel(asset, planned.subject === "pose" ? { pose: planned.item } : { clip: planned.item });
  else await writeFbxViews(asset, { clip: planned.item, scale: planned.scale!, views: [planned.view] });
  row(planned.name, Date.now() - t);
}
