/** 🎨️ Replays each authored style and scale in all three planar views during motion. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Box2, Vector2 } from "three";
import type { Asset, FileStyle, Rendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const partCount = Number(process.argv[2] ?? "1"), part = Number(process.argv[3] ?? "0");
const selection = new Set(process.argv.slice(4));
if (!Number.isInteger(part) || !Number.isInteger(partCount) || part < 0 || part >= partCount) throw Error("Expected a valid part number");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const palettes: FileStyle[] = ["aquarell", "futuristic", "goofy", "manga", "retro"].map(id => read(join(catalog, "🎭️styles", id, "🔣️.json")).style);
const rows = [];
const path = join(import.meta.dir, "🗑️generated", `catalog-styled-motion-${partCount}-${part}${selection.size ? "-selected" : ""}.json`);
const views = ["elevation", "front", "plan"] as const;
for (const [index, { id, category }] of manifest.entries.entries()) {
  if (index % partCount !== part || (selection.size && !selection.has(id))) continue;
  const dir = join(catalog, folders.get(category)!, id);
  const subject = read(join(dir, "🔣️.json")).asset as Asset;
  const styles = palettes.map(style => ({ style, rendition: read(join(dir, "🎭️styles", style.id, "🔣️.json")).rendition as Rendition }));
  const declared = Object.entries(subject.representations).filter(([, rep]) => rep.status === "authored");
  const clip = subject.clips.find(clip => clip.id === subject.presentation.defaultClip) ?? subject.clips[0]!;
  const longest = Math.max(subject.dimensions.depthM, subject.dimensions.widthM, subject.dimensions.heightM);
  let representations = 0, drawings = 0, vertices = 0;
  const errors = [], unusual = [];
  for (const style of [undefined, ...styles]) {
    const variants = declared.filter(([scale]) => style === undefined || scale in style.rendition.representations);
    for (const [scale] of variants) {
      representations++;
      for (const fraction of [.29, .71]) {
        const times = clip.durationS * fraction;
        const state = evaluateDrawing(subject, { kind: "clip", clip: clip.id, timeS: times, space: "world" }, { kind: "scale", scale: { denominator: Number(scale) } }, style);
        for (const view of views) {
          const label = `${style?.style.id ?? "realistic"}/${scale}/${view}/${fraction}`;
          const shapes = state.shapes[view];
          const bounds = new Box2();
          if (!shapes.length) errors.push(`No authored shapes in ${label}`);
          for (const shape of shapes) {
            for (const ring of shape.rings) {
              for (const point of ring) {
                vertices++;
                if (!Number.isFinite(point.x) || !Number.isFinite(point.y)) throw Error(`${id}/${label}/${shape.shape.id} has nonfinite coordinates`);
                if (shape.shape.role !== "ground") bounds.expandByPoint(new Vector2(point.x, point.y));
              }
            }
          }
          if (!bounds.isEmpty() && bounds.getSize(new Vector2()).length() > 5 * longest + 0.1) unusual.push(label);
          drawings++;
        }
      }
    }
  }
  rows.push({ id, clip: clip.id, representations, drawings, vertices, errors, unusual });
  if (errors.length || unusual.length || rows.length % 20 === 0) console.log(part, rows.length, id, errors, unusual);
  if (rows.length % 20 === 0) writeFileSync(path, JSON.stringify(rows));
}
writeFileSync(path, JSON.stringify(rows));
console.log(rows.length, "assets", rows.reduce((sum, row) => sum + row.representations, 0), "renditions/scales", rows.reduce((sum, row) => sum + row.drawings, 0), "drawings", rows.reduce((sum, row) => sum + row.vertices, 0), "vertices");
if (rows.some(row => row.errors.length)) process.exitCode = 1;
