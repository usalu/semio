/** 📦️ The rings of every projected shape of a sample of the catalog (every category, assets with body shapes first) and of some season states, as JSON for the shapely comparison. */
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🔨️modules/🍂️season/🟦️.ts`);
const read = (p: string) => JSON.parse(readFileSync(p, "utf8"));
const catalog = `${S}/🗂️catalog`;
const all: { id: string; category: string; path: string; body: boolean }[] = [];
for (const category of readdirSync(catalog)) {
  if (!existsSync(`${catalog}/${category}`) || category.includes(".")) continue;
  for (const id of readdirSync(`${catalog}/${category}`)) {
    const path = `${catalog}/${category}/${id}/🔣️.json`;
    if (!existsSync(path)) continue;
    const text = readFileSync(path, "utf8");
    if (!text.includes('"representations"')) continue;
    all.push({ id, category, path, body: /"kind":\s*"body"/.test(text) });
  }
}
const per = new Map<string, typeof all>();
for (const entry of all) per.set(entry.category, [...(per.get(entry.category) ?? []), entry]);
const sample: typeof all = [];
for (const list of per.values()) list.sort((a, b) => Number(b.body) - Number(a.body) || a.id.localeCompare(b.id));
const want = Number(process.argv[3] ?? 70);
for (let i = 0; sample.length < Math.min(want, all.length); i++) for (const list of per.values()) if (list[i] !== undefined && sample.length < want) sample.push(list[i]!);
const out: Record<string, number[][][]> = {};
const put = (name: string, asset: any, scale: number) => {
  let state: any;
  try {
    state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
  } catch (error) {
    out[`${name} 1:${scale} error ${(error as Error).message.slice(0, 80)}`] = [];
    return;
  }
  for (const view of ["elevation", "front", "plan"]) for (const e of state.shapes[view]) if (e.shape.kind === "body" || e.shape.kind === "loft" || e.shape.solid !== undefined) out[`${name} 1:${scale} ${view} ${e.shape.id}`] = e.rings.map((r: any) => r.map((p: any) => [p.x, p.y]));
};
for (const entry of sample) {
  const asset = read(entry.path).asset;
  for (const scale of [50, 100]) if (asset.volumes[`${scale}`]?.status === "authored") put(`${entry.category}/${entry.id}`, asset, scale);
}
for (const id of ["ivy-on-trellis", "hosta-clump", "snake-plant"]) {
  const asset = read(`${catalog}/🌳️vegetation/${id}/🔣️.json`).asset;
  const season = read(`${catalog}/🌳️vegetation/${id}/🍂️season/🔣️.json`).season;
  for (const stage of season.stages.slice(0, 3)) put(`season/${id}/${stage.stage}`, seasonedAsset(asset, season, { stage: stage.stage, progress: 0.5, snow: 0, drought: 0, frost: 0 }), 50);
}
console.log(`${sample.length} assets of ${per.size} categories, ${sample.filter((e) => e.body).length} with body shapes, ${Object.keys(out).length} shapes`);
writeFileSync(process.argv[2]!, JSON.stringify(out));
