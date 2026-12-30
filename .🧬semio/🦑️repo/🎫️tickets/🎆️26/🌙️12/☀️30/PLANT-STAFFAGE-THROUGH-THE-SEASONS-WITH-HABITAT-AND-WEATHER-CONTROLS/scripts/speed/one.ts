/** 🔬️ Dumps the rings of the body shapes named in the truth file. */
import { readFileSync, writeFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const out: Record<string, unknown> = {};
for (const spec of Object.keys(JSON.parse(readFileSync(process.argv[2]!, "utf8")))) {
  const [id, scale, view, shapeId] = spec.split(" ");
  const asset = JSON.parse(readFileSync(`${S}/🗂️catalog/${id}/🔣️.json`, "utf8")).asset;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale!.split(":")[1]) } });
  out[spec] = state.shapes[view!].find((e: any) => e.shape.id === shapeId).rings.map((r: any) => r.map((p: any) => [p.x, p.y]));
}
writeFileSync(process.argv[3]!, JSON.stringify(out));
