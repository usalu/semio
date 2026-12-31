/* triangles of the drawn body of plants by solid kind, old kernel quality against the tolerance tessellation, plain node: count.ts <asset:stage> … */
const R = "/Users/ueli/Documents/semio", S = `${R}/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules`, K = `${R}/🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation`;
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { tessellateWithin } = await import(`${K}/🎯️deviation/🟦️.ts`);
const { tessellateSolid } = await import(`${K}/🧱️solid/🟦️.ts`);
const { solidOf } = await import(`${S}/🧊️volume/🧊️solids/🟦️.ts`);
const { readFileSync } = await import("node:fs");
for (const spec of process.argv.slice(2)) {
  const [id, stage] = spec.split(":") as [string, string];
  const made = seasonedAsset(plantOf(id), JSON.parse(readFileSync(seasonPath(id), "utf8")).season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
  const solids = made.volumes["50"].body.map((s: any) => solidOf(s, "m"));
  const count = (mesh: (s: any) => { indices: number[] }): string => {
    const kinds: Record<string, number> = {};
    let total = 0;
    const from = performance.now();
    for (const s of solids) { const n = mesh(s).indices.length / 3; total += n; kinds[s.kind] = (kinds[s.kind] ?? 0) + n; }
    return `${total} in ${Math.round(performance.now() - from)} ms ${JSON.stringify(kinds)}`;
  };
  console.log(id, stage, "\n  old", count((s) => tessellateSolid(s, { chordM: 0.002, minSegments: 12, maxSegments: 64 })), "\n  new", count((s) => tessellateWithin(s, 0.001 / Math.sqrt(1.5))));
}
