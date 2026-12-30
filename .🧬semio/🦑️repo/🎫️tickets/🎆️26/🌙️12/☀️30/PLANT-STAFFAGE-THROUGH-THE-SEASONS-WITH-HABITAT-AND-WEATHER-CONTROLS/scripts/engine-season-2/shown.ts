/** 👁️ How many solids of a season stage each view shows wholly, partly or not: `<bun> shown.ts <asset> <stage>`. */
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { plantOf, seasonPath } = await import(`${S}/🔨️modules/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🔨️modules/🍂️season/🟦️.ts`);
const { sceneIn } = await import(`${S}/🔨️modules/🍂️season/🔭️standing/🟦️.ts`);
const { restFrames } = await import(`${S}/🔨️modules/🦴️rig/🟦️.ts`);
const { worldMeshes } = await import(`${S}/🔨️modules/🍂️season/🧲️attachment/🟦️.ts`);
const [id, stage] = process.argv.slice(2) as [string, string];
const asset = plantOf(id);
const season = JSON.parse((await import("node:fs")).readFileSync(seasonPath(id), "utf8")).season;
const body = seasonedAsset(asset, season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 }).volumes["50"].body;
const scene = sceneIn(asset, body, "elevation");
const counts = new Map<string, number>();
const span = new Map<string, number[]>();
for (const solid of body) {
  const key = `${solid.material} ${scene.shown(solid.id)}`;
  counts.set(key, (counts.get(key) ?? 0) + 1);
  const z = worldMeshes(asset, solid).flatMap((m: any) => [m.lo[2], m.hi[2]]);
  const old = span.get(solid.material) ?? [Infinity, -Infinity];
  span.set(solid.material, [Math.min(old[0]!, ...z), Math.max(old[1]!, ...z)]);
}
console.log([...counts].sort(), [...span]);
void restFrames;
