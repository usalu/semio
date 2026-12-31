/* the heaviest ellipsoid shapes of one seasoned plant, plain node: radii.ts <asset> <stage> */
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const [id, stage] = process.argv.slice(2) as [string, string];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { readFileSync } = await import("node:fs");
const made = seasonedAsset(plantOf(id), JSON.parse(readFileSync(seasonPath(id), "utf8")).season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
const rows = new Map<string, number>();
for (const s of made.volumes["50"].body) {
  if (s.kind !== "ellipsoid") continue;
  const k = s.radii.map((r: number, i: number) => Math.round(r * Math.abs(s.transform?.scale?.[i] ?? 1) * 1000)).sort((a: number, b: number) => b - a).join("×");
  rows.set(k, (rows.get(k) ?? 0) + (s.repeat?.count ?? 1));
}
console.log(id, [...rows].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([k, n]) => `${k}mm ${n}`).join(", "), "shapes", rows.size);
