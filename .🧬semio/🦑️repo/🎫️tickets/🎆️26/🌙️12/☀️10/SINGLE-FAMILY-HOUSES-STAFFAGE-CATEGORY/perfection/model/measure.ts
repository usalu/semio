/** 📏️ Measures one house at places: bun measure.ts <asset.json> ray x,h,y x,h,y … | column x,y … | find id-part */
import { readFileSync } from "node:fs";
import { modelBodies } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🟦️.ts";
import { sceneOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";

const [file, ...args] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const body = modelBodies(asset)[process.env.SCALE === "100" ? 1 : 0]!;
const scene = sceneOf(body.solids);
const n = (s: string) => s.split(",").map(Number) as [number, number, number];
for (let i = 0; i < args.length; ) {
  const mode = args[i++];
  if (mode === "ray") {
    const a = n(args[i++]!), b = n(args[i++]!);
    console.log("ray", a.join(","), "->", b.join(","), scene.spans(a, b).map((s) => `${s.solid.id}[${s.solid.material}] ${s.from.toFixed(3)}..${s.to.toFixed(3)}`).join("; ") || "nothing");
  } else if (mode === "column") {
    const [x, y] = n(args[i++]!);
    console.log("column", x, y, scene.column(x + 1e-4, y + 1e-4).map((s) => `${s.solid.id} ${s.from.toFixed(3)}..${s.to.toFixed(3)}`).join("; ") || "nothing");
  } else {
    const part = args[i++]!;
    for (const s of body.solids.filter((s) => s.id.includes(part))) {
      const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
      s.positions.forEach((v, k) => { lo[k % 3] = Math.min(lo[k % 3]!, v); hi[k % 3] = Math.max(hi[k % 3]!, v); });
      console.log(s.id, s.material, s.role, "x", lo[0]!.toFixed(2), hi[0]!.toFixed(2), "h", lo[1]!.toFixed(2), hi[1]!.toFixed(2), "y", lo[2]!.toFixed(2), hi[2]!.toFixed(2));
    }
  }
}
