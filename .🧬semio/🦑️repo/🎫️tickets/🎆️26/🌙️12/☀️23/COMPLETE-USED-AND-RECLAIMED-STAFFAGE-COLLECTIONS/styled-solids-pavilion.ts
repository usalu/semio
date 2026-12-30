/** 🔎️ Draws `used-park-pavilion` in manga from the back right with join lines red and edge lines blue, and lists the line items that reach the floor slab. With `crossed` the slab is drawn as four crossing coplanar boxes, its form before the manga session replaced it by one octagon. Run: `<bun> styled-solids-pavilion.ts <out-folder> [scale] [crossed]`. */
import { mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
await loadAxonometric();
const out = process.argv[2]!;
const scale = Number(process.argv[3] ?? 100);
mkdirSync(out, { recursive: true });
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["used-park-pavilion"]))).loaded.find((l: any) => l.asset.id === "used-park-pavilion");
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style).find((s: any) => s.id === "manga");
const { rendition } = await readRendition(loaded.categoryFolder, loaded.folder, "manga", DEFAULT_CATALOG_ROOT);
if (process.argv[4] === "crossed") {
  const volume = (rendition.volumes as any)[`${scale}`];
  const slab = volume.body.find((solid: any) => solid.id === "slab");
  const rectangle = (angle: number): number[][] => [[-2.2, -0.9113], [2.2, -0.9113], [2.2, 0.9113], [-2.2, 0.9113]].map(([u, v]) => [u! * Math.cos(angle) - v! * Math.sin(angle), u! * Math.sin(angle) + v! * Math.cos(angle)]);
  volume.body.splice(volume.body.indexOf(slab), 1, ...[0, 1, 2, 3].map((i) => ({ ...slab, id: `slab-${i}`, profile: rectangle((i * Math.PI) / 4) })));
}
const state = evaluate(loaded.asset, { kind: "pose", pose: loaded.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } }, { style, rendition });
const scene = depict(state, { ...textlessDepictionOptions("manga", "light-solid", scale, "axonometric"), axonometric: { kind: "free", azimuthDeg: 145, elevationDeg: 25 }, marginMm: 1.5 }, {});
const lines = scene.layers.flatMap((l: any) => l.items).filter((i: any) => i.id.startsWith("join:") || i.id.startsWith("edge:"));
for (const item of lines) if (item.id.split(":").some((part: string) => part.startsWith("slab"))) console.log(item.id, item.commands.length);
const coloured = { ...scene, layers: scene.layers.map((l: any) => ({ ...l, items: l.items.map((i: any) => (i.id.startsWith("join:") ? { ...i, stroke: { ...i.stroke, color: "#ff0000" } } : i.id.startsWith("edge:") ? { ...i, stroke: { ...i.stroke, color: "#0060ff" } } : i)) })) };
const svg = join(out, `pavilion-${scale}.svg`);
writeFileSync(svg, writeSvg(coloured));
const w = Math.ceil(scene.widthMm * 14), h = Math.ceil(scene.heightMm * 14);
writeFileSync(join(out, "p.html"), `<html><body style="margin:0"><img src="pavilion-${scale}.svg" width="${w}" height="${h}"></body></html>`);
spawnSync("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${join(out, `pavilion-${scale}.png`)}`, `--window-size=${w},${h}`, `file://${join(out, "p.html")}`], { stdio: "ignore" });
console.log(w, h);
