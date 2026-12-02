/** 🛞 Checks the intended support and transport paths across complete movement intervals. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";
import vectors from "./mechanical-contact-vectors.json";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(staffage, "🔨️modules/🧮️evaluation/🟦️.ts"));
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const failures = [];
for (const vector of vectors) {
  const { asset: slug, clip, anchor, fromS, toS, measure } = vector;
  const entry = manifest.entries.find(({ id }: { id: string }) => id === slug);
  const category = manifest.categories.find(({ id }: { id: string }) => id === entry.category);
  const asset = read(join(catalog, category.folder, slug, "🔣️.json")).asset;
  const point = (timeS: number) => {
    const { at, z } = evaluateDrawing(asset, { kind: "clip", clip, timeS }).anchors[anchor];
    return new Vector3(at.x, at.y, z);
  };
  const initial = point(fromS);
  let largestM = 0;
  for (let i = 0; i <= 120; i++) {
    const sample = point(fromS + (toS - fromS) * i / 120);
    const delta = sample.clone().sub(initial);
    const distances = { hold: delta.length(), height: Math.abs(delta.y), horizontal: Math.hypot(delta.x, delta.z), ground: Math.abs(sample.y) };
    largestM = Math.max(largestM, distances[measure as keyof typeof distances]);
  }
  if (!(largestM <= vector.maximumM)) failures.push({ ...vector, largestM });
}
if (failures.length) throw Error(JSON.stringify(failures, null, 2));
console.log(`Passed ${vectors.length} mechanical contact intervals`);
