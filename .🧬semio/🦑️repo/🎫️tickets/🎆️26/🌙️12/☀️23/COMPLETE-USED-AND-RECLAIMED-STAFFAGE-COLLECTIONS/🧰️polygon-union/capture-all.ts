import { closeSync, openSync, renameSync, writeSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const S = resolve(import.meta.dir, "../🎓️teaching/🏛️architecture/🧍️staffage");
const at = (path: string): Promise<any> => import(pathToFileURL(join(S, "🔨️modules", path)).href);
const files = await at("🗂️catalog/📥️files/🟦️.ts");
const { evaluateDrawing } = await at("🧮️evaluation/🟦️.ts");
const styles = new Map<string, any>((await files.loadStyles()).map((e: any) => [e.style.id, e.style]));
const [shard, shards, out] = [Number(process.argv[2]), Number(process.argv[3]), process.argv[4]!];
const only = process.env.ASSETS?.split(",");
const all = (await files.assetPathsFromFiles()).filter((e: any) => !only || only.includes(e.folder));
const paths = all.filter((_: any, i: number) => i % shards === shard);
const stats = { assets: 0, states: 0, calls: 0, distinct: 0, unionErrors: 0, evaluateErrors: 0 };
let where = "", chunk = 0, rows: string[] = [], size = 0;
const seen = new Set<string>();
const flush = async () => {
  if (rows.length === 0) return;
  const name = join(out, `${shard}-${process.pid}-${chunk++}`);
  const fd = openSync(name + ".part", "w"); writeSync(fd, rows.join("")); closeSync(fd); renameSync(name + ".part", name + ".jsonl");
  rows = []; size = 0;
};
(globalThis as any).__record = (input: any, rings: any, error?: string) => {
  stats.calls++;
  const text = JSON.stringify(input.map((r: any[]) => r.map((p) => [p.x, p.y])));
  const key = Bun.hash(text).toString(36) + text.length;
  if (seen.has(key)) return;
  seen.add(key); stats.distinct++;
  if (error) { stats.unionErrors++; console.log("UNION ERROR", where, error); }
  const row = `{"where":${JSON.stringify(where)},"input":${text},"new":${JSON.stringify(error ?? rings.map((r: any[]) => r.map((p) => [p.x, p.y])))}}\n`;
  rows.push(row); size += row.length;
};
stats.assets = Number(process.env.START ?? 0);
for (const entry of paths.slice(stats.assets)) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  const drawings: any[] = [undefined];
  for (const id of await files.availableStyles(loaded.categoryFolder, asset.id)) {
    const document = id === "realistic" ? null : await files.readRendition(loaded.categoryFolder, asset.id, id);
    if (document !== null) drawings.push({ style: styles.get(id), rendition: document.rendition });
  }
  for (const styling of drawings) for (const denominator of [50, 100, 200, 500]) for (const { id } of asset.poses) {
    where = `${asset.id} ${styling?.style.id ?? "realistic"} 1:${denominator} ${id}`;
    stats.states++;
    try { evaluateDrawing(asset, { kind: "pose", pose: id }, { kind: "scale", scale: { denominator } }, styling); } catch (error) { stats.evaluateErrors++; console.log("evaluate fails", where, String(error).slice(0, 160)); }
    if (size > 4e6) { await flush(); while (readdirSync(out).filter((f) => f.endsWith(".jsonl")).length > 60) await Bun.sleep(1000); }
  }
  stats.assets++;
  console.log(`done ${stats.assets}/${paths.length} ${asset.id} ${JSON.stringify(stats)}`);
}
await flush();
await Bun.write(join(out, `${shard}.end`), "");
console.log(`TOTAL assets ${paths.length} of ${all.length} ${JSON.stringify(stats)}`);
