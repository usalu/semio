/** 🧭️ Lists the pairs of shapes on different bones whose authored paint order contradicts their depth at rest (such a pair never swaps in a pose and jams the paint order there): `<bun> rank-check.ts <slug> [--bones]`. */
import { join, resolve } from "node:path";
const S = resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { restShapeDepth } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const slug = process.argv[2]!;
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const { rendition } = await readRendition(loaded.categoryFolder, loaded.folder, "retro", DEFAULT_CATALOG_ROOT);
for (const [scale, representation] of Object.entries<any>(rendition.representations))
  for (const view of ["elevation", "front", "plan"]) {
    const shapes = representation.geometry[view].map((s: any, i: number) => ({ id: s.id, bone: s.bone, z: s.z, i, d: restShapeDepth(loaded.asset, s, view, representation) })).sort((a: any, b: any) => a.z - b.z || a.i - b.i);
    const bad: any[] = [];
    shapes.forEach((a: any, i: number) => shapes.slice(i + 1).forEach((b: any) => { if (a.bone !== b.bone && a.d - b.d > 0.002) bad.push([a, b]); }));
    const count = new Map<string, number>();
    for (const [a, b] of bad) for (const s of [a, b]) count.set(s.id, (count.get(s.id) ?? 0) + 1);
    const name = (id: string) => { const s = shapes.find((x: any) => x.id === id); return `${id}(z ${s.z.toFixed(3)} d ${s.d.toFixed(3)} n${count.get(id)})`; };
    console.log(`1:${scale} ${view}: ${bad.length} contradictions; ${[...count.entries()].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([id]) => name(id)).join(" ")}`);
  }
