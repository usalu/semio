/** 📏️ Live size of the procedural model of one pose: `bun 📏️pose-model.ts <asset>` builds it at each scale alone, with and without the flow geometry, and all scales together, and prints the heap after a forced collection. */
import { spawnSync } from "node:child_process";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { assetPathsFromFiles, readStreamedAsset } = await import(`${S}/🔨️modules/🗂️catalog/📥️files/🟦️.ts`);
const { modelOfAsset } = await import(`${S}/🔨️modules/🧊️volume/🟦️.ts`);
const entry = (await assetPathsFromFiles()).find((e: any) => e.folder === process.argv[2])!;
const { asset } = await readStreamedAsset(entry);
const pose = asset.poses[0].id;
const mb = (n: number) => Math.round(n / 1048576);
const fp = (): number => { const m = /Footprint: ([\d.]+) (KB|MB|GB)/.exec(spawnSync("footprint", ["-p", String(process.pid)], { encoding: "utf8" }).stdout); return m === null ? NaN : Math.round(Number(m[1]) * ({ KB: 1 / 1024, MB: 1, GB: 1024 } as const)[m[2] as "KB"]); };
const row = (label: string, keep: unknown) => { (globalThis as any).Bun?.gc(true); const m = process.memoryUsage(); console.log(`${label.padEnd(28)} rss ${mb(m.rss)} fp ${fp()} heap ${mb(m.heapUsed)} maxRSS ${mb(process.resourceUsage().maxRSS * 1024)} ${keep === null ? "" : `solids ${(keep as any).solids.length} nodes ${(keep as any).nodes.length}`}`); };
row("start", null);
for (const [label, options] of [["scale 50", { scales: [50] }], ["scale 50 no flow", { scales: [50], flowGeometry: false }], ["scale 500", { scales: [500] }], ["all scales", {}], ["all scales no flow", { flowGeometry: false }]] as const) {
  const t = Date.now();
  const document = await modelOfAsset(asset, { ...options, at: { kind: "pose", pose }, poses: [pose], clips: [] });
  row(`${label} (${Date.now() - t} ms)`, document);
}
