/** 🔎️ The strokes that are drawn as a line because their solid covers no area: `bun appeared.ts <asset> <scale> [pose]`, with the length of every line in paper millimetres. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const at = (path: string): Promise<any> => import(pathToFileURL(join(S, "🔨️modules", path)).href);
const files = await at("🗂️catalog/📥️files/🟦️.ts");
const { evaluateDrawing } = await at("🧮️evaluation/🟦️.ts");
const [folder, scale, chosen] = process.argv.slice(2) as [string, string, string?];
const loaded = await files.readStreamedAsset((await files.assetPathsFromFiles()).find((entry: any) => entry.folder === folder));
const pose = chosen ?? loaded.asset.presentation.defaultPose;
const state = evaluateDrawing(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } });
for (const view of ["elevation", "front", "plan"] as const)
  for (const { shape, rings, closed } of state.shapes[view])
    if (!closed && shape.solid?.kind === "extruded") console.log(view, shape.id, shape.filled, shape.solid.sweep, shape.solid.z0, shape.solid.z1, JSON.stringify(shape.points ?? shape.kind).slice(0, 60), rings.map((r: any) => ((Math.hypot(r[1].x - r[0].x, r[1].y - r[0].y) * 1000) / Number(scale)).toFixed(4)).join(" "));
