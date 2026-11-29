/** 🖼️ The bytes of the SVG of assets with the live writer: svg-sizes.ts [--views light-line,thermal] [--viewpoints elevation,front,plan,axonometric] [--poses all] [--compact] <asset id | file.json>… prints one `SVG` line per drawing (bytes, drawing items, path items whose data another item repeats and the bytes of those repeats) and one `SVGMAX` line per asset. */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { defaultDepictionOptions, depictAsync } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { views: { type: "string" }, viewpoints: { type: "string" }, poses: { type: "string" }, compact: { type: "boolean" }, scales: { type: "string" } } });
const views = (values.views ?? "light-line,light-solid,thermal,forces").split(",");
const viewpoints = (values.viewpoints ?? "elevation,front,plan").split(",");
for (const target of positionals) {
  const asset = target.endsWith(".json") ? JSON.parse(readFileSync(target, "utf8")).asset : (await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === target)!)).asset;
  const poses = values.poses === "all" ? asset.poses.filter((p: { key?: boolean }) => p.key !== true).map((p: { id: string }) => p.id) : [asset.poses[0].id];
  let max = 0, where = "", total = 0;
  for (const scale of (values.scales ?? "50,100,200,500").split(",").map(Number).filter((d) => asset.representations[String(d)]?.status === "authored"))
    for (const pose of poses) {
      const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } as never });
      for (const viewpoint of viewpoints)
        for (const view of views) {
          const started = Date.now();
          let scene;
          try { scene = await depictAsync(state, defaultDepictionOptions(view as never, "en", scale, viewpoint as never)); } catch (error) { console.log(`SVG ${asset.id} 1:${scale} ${pose} ${viewpoint} ${view} ERROR ${String(error).slice(0, 200)}`); continue; }
          const svg = writeSvg(scene, values.compact ? { compact: true } : {});
          const seen = new Map<string, number>();
          let items = 0, repeats = 0, repeatBytes = 0;
          for (const m of svg.matchAll(/ d="([^"]*)"/gu)) { items++; const n = seen.get(m[1]!) ?? 0; if (n > 0) { repeats++; repeatBytes += m[1]!.length; } seen.set(m[1]!, n + 1); }
          total += svg.length;
          if (svg.length > max) { max = svg.length; where = `1:${scale} ${pose} ${viewpoint} ${view}`; }
          console.log(`SVG ${asset.id} 1:${scale} ${pose} ${viewpoint} ${view} ${svg.length} bytes, ${items} paths, ${repeats} repeats (${repeatBytes} bytes) ${Date.now() - started} ms`);
        }
    }
  console.log(`SVGMAX ${asset.id} max ${max} bytes (${(max / 1048576).toFixed(2)} MiB) at ${where}; total ${total} bytes`);
}
