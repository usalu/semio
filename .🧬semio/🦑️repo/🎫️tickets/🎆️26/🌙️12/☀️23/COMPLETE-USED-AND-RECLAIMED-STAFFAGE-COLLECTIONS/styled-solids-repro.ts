/** 🔬️ Reproduction: which solids of a styled body the product and the realistic-pen clone of the preview tool drop when a role has no pen. Run: `<bun> styled-solids-repro.ts`. */
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { fixture } = await load("🧪️tests/🧰️support/🧰️.ts");
const { depict, defaultDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
await loadAxonometric();
const asset = fixture("👤️sample-figure").asset;
const style = fixture("🎭️styles/style").style;
const rendition = fixture("🎭️styles/rendition").rendition;
const without = (pens: any) => ({ ...pens, detail: null });
const selector = { kind: "scale", scale: { denominator: 50 } };
const bare = structuredClone(asset);
bare.representations["50"].pens = without(bare.representations["50"].pens);
const clone = structuredClone(bare);
clone.volumes["50"] = { ...clone.volumes["50"], body: rendition.volumes["50"].body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
const drawn = (scene: any): Set<string> => new Set(scene.layers.flatMap((l: any) => l.items).flatMap((i: any) => (i.id.startsWith("shape:") ? [i.id.split(":")[1]] : [])));
const cases = {
  "product, realistic detail pen null": [evaluate(bare, { kind: "pose", pose: "stand" }, selector, { style, rendition }), "goofy"],
  "product, style detail pen null": [evaluate(asset, { kind: "pose", pose: "stand" }, selector, { style: { ...style, pens: { ...style.pens, "50": without(style.pens["50"]) } }, rendition }), "goofy"],
  "preview clone without styling, realistic detail pen null": [evaluate(clone, { kind: "pose", pose: "stand" }, selector), "realistic"],
} as const;
for (const [name, [state, id]] of Object.entries(cases)) {
  const seen = new Set<string>();
  for (const azimuthDeg of [-35, 35, -145, 145]) for (const s of drawn(depict(state, { ...defaultDepictionOptions(id, "light-solid", "en", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg: 20 } }))) seen.add(s);
  console.log(name, "| missing:", rendition.volumes["50"].body.map((s: any) => s.id).filter((s: string) => !seen.has(s)).join(", ") || "none");
}
