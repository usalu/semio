/* the lofts of one seasoned plant with their end radii and the segments the drawing gives them, plain node: lofts.ts <asset> <stage> */
const R = "/Users/ueli/Documents/semio", S = `${R}/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules`, K = `${R}/🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation`;
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { deviationOf } = await import(`${K}/🎯️deviation/🟦️.ts`);
const { readFileSync } = await import("node:fs");
const [id, stage] = process.argv.slice(2) as [string, string];
const made = seasonedAsset(plantOf(id), JSON.parse(readFileSync(seasonPath(id), "utf8")).season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
const tube = (s: any): number => {
  let n = 12;
  while (n < 192 && deviationOf(s, n) > 0.001 / Math.sqrt(1.5)) n = Math.max(48, 2 * n);
  return n;
};
const ends = made.volumes["50"].body.filter((s: any) => s.kind === "loft").map((s: any) => ({ s, n: tube(s) }));
const near = (a: number[], b: number[]): boolean => Math.hypot(a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!) < 0.05;
const pairs: string[] = [];
for (const [i, a] of ends.entries()) for (const b of ends.slice(i + 1)) if (a.s.bone === b.s.bone && a.n !== b.n && a.s.sections.filter((q: any) => b.s.sections.some((r: any) => near(q.at, r.at))).length > 1) pairs.push([a, b].map(({ s, n }) => `${s.id} n=${n} ${s.sections.map((q: any) => `${Math.round(q.rx * 1000)}@${q.at.map((v: number) => v.toFixed(2)).join(",")}`).join(" ")}`).join(" | "));
console.log(pairs.length, "\n" + pairs.slice(0, 6).join("\n"));
