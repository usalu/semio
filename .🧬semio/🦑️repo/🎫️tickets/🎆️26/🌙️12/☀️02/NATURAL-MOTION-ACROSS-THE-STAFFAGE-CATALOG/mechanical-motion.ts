/** 🧰 Checks catalogue motion vectors against evaluated bone frames in metres and degrees. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Quaternion, Vector3 } from "three";
import vectors from "./mechanical-motion-vectors.json";

type Point = { x: number; y: number; z: number };
type Frame = { o: Point; u: Point; v: Point; w: Point };
type Sample = (timeS: number) => Frame;
const point = ({ x, y, z }: Point) => new Vector3(x, y, z);
const distance = (a: Frame, b: Frame) => point(a.o).distanceTo(point(b.o));
const orientation = ({ u, v, w }: Frame) => new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(point(u), point(v), point(w)));
const angle = (a: Frame, b: Frame) => orientation(a).angleTo(orientation(b)) * 180 / Math.PI;

const measurements = {
  "held-from-start": (sample: Sample, time: number) => distance(sample(0), sample(time)),
  "turned-from-start": (sample: Sample, time: number) => angle(sample(0), sample(time)),
  "stop-speed": (sample: Sample, time: number) => distance(sample(time - .001), sample(time)) / .001,
  "turn-per-second": (sample: Sample, time: number) => angle(sample(time - .05), sample(time)) / .05,
  rotation: (sample: Sample, time: number) => angle(sample(time - .0001), sample(time)),
  position: (sample: Sample, time: number) => distance(sample(time - .0001), sample(time)),
  seam: (sample: Sample, time: number) => distance(sample(time - .02), sample(time)),
  height: (sample: Sample, time: number) => sample(time).o.y,
};

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(staffage, "🔨️modules/🧮️evaluation/🟦️.ts"));
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const failures = [];
for (const vector of vectors) {
  const { asset: slug, clip, bone, timeS, measure } = vector;
  const entry = manifest.entries.find(({ id }: { id: string }) => id === slug);
  const category = manifest.categories.find(({ id }: { id: string }) => id === entry.category);
  const asset = read(join(catalog, category.folder, slug, "🔣️.json")).asset;
  const sample: Sample = (timeS) => evaluateDrawing(asset, { kind: "clip", clip, timeS }).bones[bone].frame;
  const value = measurements[measure as keyof typeof measurements](sample, timeS);
  const pass = vector.expected === undefined ? value <= vector.maximum! : Math.abs(value - vector.expected) < .001;
  if (!pass) failures.push({ ...vector, value });
}
if (failures.length) throw Error(JSON.stringify(failures, null, 2));
console.log(`Passed ${vectors.length} mechanical motion checks`);
