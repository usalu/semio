/** 🔎️ Every published drawing that shows a stroke as a line because its solid covers no area: asset, style, scale, view and shape, over the default pose (`all` as third argument: every pose). `bun vanishing.ts <shard> <shards> [all]`. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const at = (path: string): Promise<any> => import(pathToFileURL(join(S, "🔨️modules", path)).href);
const files = await at("🗂️catalog/📥️files/🟦️.ts");
const { evaluateDrawing } = await at("🧮️evaluation/🟦️.ts");
const { penOfShape, sourceOf } = await at("🎨️depiction/🧩️shapes/🟦️.ts");
const styles = new Map<string, any>((await files.loadStyles()).map((entry: any) => [entry.style.id, entry.style]));
const [shard, shards] = process.argv.slice(2, 4).map(Number) as [number, number];
for (const entry of (await files.assetPathsFromFiles()).filter((_: any, index: number) => index % shards === shard)) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  const found = new Map<string, Set<string>>();
  for (const id of ["realistic", ...(await files.availableStyles(loaded.categoryFolder, asset.id)).filter((id: string) => id !== "realistic")]) {
    const document = id === "realistic" ? null : await files.readRendition(loaded.categoryFolder, asset.id, id);
    if (id !== "realistic" && document === null) continue;
    for (const denominator of [50, 100, 200, 500])
      for (const { id: pose } of asset.poses.filter((pose: any) => process.argv[4] === "all" || pose.id === asset.presentation.defaultPose)) {
        let state: any;
        try { state = evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, document === null ? undefined : { style: styles.get(id), rendition: document.rendition }); } catch { continue; }
        const source = sourceOf(state);
        for (const view of ["elevation", "front", "plan"] as const)
          for (const { shape, rings, closed } of state.shapes[view])
            if (!closed && shape.solid?.kind === "extruded" && !shape.filled && penOfShape(source.pens, shape) !== null && rings.some((r: any) => Math.hypot(r[1].x - r[0].x, r[1].y - r[0].y) > 1e-6)) {
              const key = `${id} 1:${denominator} ${view}`;
              found.set(key, (found.get(key) ?? new Set()).add(shape.id));
            }
      }
  }
  if (found.size > 0) console.log(`HIT ${asset.id} ${[...found].map(([key, ids]) => `${key}=${ids.size}`).join("; ")}`);
}
console.log("TOTAL done");
