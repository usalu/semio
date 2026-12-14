/** 🦴️ Bones of a house rendition that the realistic drawing of that scale does not use: per such bone, in every pose and at the middle and the end of every clip, how far its shapes move from the default pose and how far each drawn shape is from its own solid of the 3D body (same id, box edges per view); the limit is 0.2 mm on paper.
 * bun 🏠️house-bones.ts --asset <slug> --scale <denominator> */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(dirname(fileURLToPath(import.meta.url))), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset")!, SCALE = Number(flags.get("scale") ?? 50), KEY = String(SCALE), mm = SCALE / 1000, LIMIT = 0.2 * mm;
const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const style = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === "futuristic");
const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, "futuristic", root)).rendition;
const asset = loaded.asset, clone = structuredClone(asset);
clone.representations[KEY].geometry = rendition.representations[KEY].geometry;
clone.volumes[KEY] = { ...clone.volumes[KEY], body: rendition.volumes[KEY].body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
const bonesOf = (geometry: any): Set<string> => new Set(Object.values(geometry).flatMap((shapes: any) => shapes.map((s: any) => s.bone)));
const real = bonesOf(asset.representations[KEY].geometry);
const extra = [...bonesOf(rendition.representations[KEY].geometry)].filter((b) => !real.has(b)).sort();
if (extra.length === 0) { console.log(`bones 1:${SCALE}: every bone of the drawing is one the realistic drawing uses`); process.exit(0); }
const boneOf = new Map<string, string>();
for (const shapes of Object.values(rendition.representations[KEY].geometry) as any[]) for (const s of shapes) boneOf.set(s.id, s.bone);
const AXES = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
const selector = { kind: "scale", scale: { denominator: SCALE } } as const;
type Boxes = Map<string, number[]>;
const grow = (boxes: Boxes, key: string, x: number, y: number): void => { const b = boxes.get(key) ?? [Infinity, Infinity, -Infinity, -Infinity]; b[0] = Math.min(b[0]!, x); b[1] = Math.min(b[1]!, y); b[2] = Math.max(b[2]!, x); b[3] = Math.max(b[3]!, y); boxes.set(key, b); };
const at = (query: any): { drawn: Boxes; body: Boxes } => {
  const state = evaluate(clone, query, selector), sheet = evaluate(asset, query, selector, { style, rendition });
  const slots = new Slots();
  const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(clone, SCALE, "body")) } }, slots }, state, {});
  const soup = poseSoup(clone, frame, slots.map, SCALE, "body");
  const drawn: Boxes = new Map(), body: Boxes = new Map();
  for (const [view, [px, py]] of Object.entries(AXES)) {
    for (const e of sheet.shapes[view] as any[]) if (extra.includes(boneOf.get(e.shape.id) ?? "")) for (const ring of e.rings) for (const q of ring) grow(drawn, `${e.shape.id} ${view}`, q.x, q.y);
    for (let t = 0; t < soup.part.length; t++) {
      const p = soup.parts[soup.part[t]!]!;
      const id = boneOf.has(p.id) ? p.id : p.id.replace(/-\d+$/u, "");
      if (p.kind !== "solid" || !extra.includes(boneOf.get(id) ?? "")) continue;
      for (let c = 0; c < 3; c++) { const i = soup.indices[3 * t + c]!, v = [soup.vertices[3 * i + 2]!, soup.vertices[3 * i + 1]!, soup.vertices[3 * i]!]; grow(body, `${id} ${view}`, v[px]!, v[py]!); }
    }
  }
  return { drawn, body };
};
const far = (a: number[], b: number[]): number => Math.max(...a.map((v, i) => Math.abs(v - b[i]!)));
const queries: [string, any][] = [...asset.poses.map((p: any) => [p.id, { kind: "pose", pose: p.id }]), ...asset.clips.flatMap((c: any) => [[`${c.id}@${c.durationS / 2}s`, { kind: "clip", clip: c.id, timeS: c.durationS / 2 }], [`${c.id}@${c.durationS}s`, { kind: "clip", clip: c.id, timeS: c.durationS }]])] as never;
const rest = at({ kind: "pose", pose: asset.presentation.defaultPose });
const moved = new Map<string, [number, string]>(), off = new Map<string, [number, string]>();
for (const [name, query] of queries) {
  const now = at(query);
  for (const [key, box] of now.drawn) {
    const bone = boneOf.get(key.split(" ")[0]!)!;
    const shift = far(box, rest.drawn.get(key)!), gap = now.body.has(key) ? far(box, now.body.get(key)!) : Infinity;
    if (shift > (moved.get(bone)?.[0] ?? -1)) moved.set(bone, [shift, name]);
    if (gap > (off.get(bone)?.[0] ?? -1)) off.set(bone, [gap, `${key} in ${name}`]);
  }
}
let bad = false;
for (const bone of extra) {
  const count = [...boneOf.values()].filter((b) => b === bone).length, [shift, where] = moved.get(bone) ?? [0, "-"], [gap, which] = off.get(bone) ?? [0, "-"];
  if (gap > LIMIT) bad = true;
  console.log(`bones 1:${SCALE} ${bone}: ${count} shapes, moves up to ${shift.toFixed(3)} m (${where}), drawing against body worst ${gap.toFixed(4)} m (${which})${gap > LIMIT ? " OVER!" : ""}`);
}
process.exit(bad ? 1 : 0);
