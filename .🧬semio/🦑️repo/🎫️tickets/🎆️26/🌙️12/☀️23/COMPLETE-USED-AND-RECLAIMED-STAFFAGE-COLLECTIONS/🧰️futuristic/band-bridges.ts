/** 🌉️ Lists the zero-width bridges that the band fill leaves across the openings of concave shapes, in every pose, scale and view.
 *
 * Run: `<bun> band-bridges.ts <slug>`
 */
import { assetOf, futuristic, load } from "./common.ts";

const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const { style } = await futuristic();
const { asset, rendition } = await assetOf(process.argv[2]!);
let bands = 0;
for (const { id: pose } of asset.poses) for (const denominator of [50, 100, 200, 500]) for (const viewpoint of ["elevation", "front", "plan"]) {
  const svg: string = writeSvg(depict(evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, { style, rendition }), { ...textlessDepictionOptions("futuristic", "light-solid", denominator, viewpoint), marginMm: 1.5 }));
  for (const tag of svg.match(/<g id="band-[^>]*><path[^>]*>/gu) ?? []) {
    bands++;
    const id = /band-[^"]+/u.exec(tag)![0];
    const d = / d="([^"]+)"/u.exec(tag)![1]!;
    let worst = 0;
    for (const ring of d.split(/[Zz]/u)) {
      const n = (ring.match(/-?\d*\.?\d+(?:e-?\d+)?/gu) ?? []).map(Number);
      const p: number[][] = [];
      for (let i = 0; i + 1 < n.length; i += 2) p.push([n[i]!, n[i + 1]!]);
      const cut = new Map<string, number[][]>();
      p.forEach((a, i) => { const b = p[(i + 1) % p.length]!; const dx = b[0]! - a[0]!, dy = b[1]! - a[1]!; if (Math.hypot(dx, dy) < 0.02 || Math.abs(Math.abs(dx) - Math.abs(dy)) > 0.012 || dx * dy > 0) return; const key = String(Math.round((a[0]! + a[1]!) / 0.02)); cut.set(key, [...(cut.get(key) ?? []), [Math.min(a[0]!, b[0]!), Math.max(a[0]!, b[0]!)]]); });
      for (const spans of cut.values()) for (let i = 0; i < spans.length; i++) for (let j = i + 1; j < spans.length; j++) worst = Math.max(worst, (Math.min(spans[i]![1]!, spans[j]![1]!) - Math.max(spans[i]![0]!, spans[j]![0]!)) * Math.SQRT2);
    }
    if (worst > 0.03) console.log(pose, `1:${denominator}`, viewpoint, id, `${worst.toFixed(2)} mm`);
  }
}
console.log("bands", bands);
