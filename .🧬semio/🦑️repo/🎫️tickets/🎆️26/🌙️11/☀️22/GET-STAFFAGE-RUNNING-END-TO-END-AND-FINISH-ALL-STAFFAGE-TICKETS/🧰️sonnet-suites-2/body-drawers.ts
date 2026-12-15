import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
const out: string[] = [];
for (const entry of await assetPathsFromFiles()) {
  const { asset } = (await readStreamedAsset(entry)) as any;
  const yes = [500, 200, 100, 50].some((s) => asset.volumes[String(s)]?.status === "authored" && asset.representations[String(s)].status === "authored" && ["side", "front", "plan", "elevation"].some((v) => (asset.representations[String(s)].geometry[v] ?? []).some((sh: any) => sh.kind === "body")));
  if (yes) out.push(entry.folder);
}
console.log(JSON.stringify(out.sort()));
