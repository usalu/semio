/** 🎚️ Samples authored staffage clips with the real rig evaluator and records motion review evidence. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(pathToFileURL(join(staffage, "🔨️modules/🧮️evaluation/🟦️.ts")).href);
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const selected = new Set(process.argv.slice(3));
const target = resolve(import.meta.dir, "🗑️generated", "motion-scan.json");
type Point = { readonly x: number; readonly y: number; readonly z: number };
const delta = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
const dot = (a: Point, b: Point) => a.x * b.x + a.y * b.y + a.z * b.z;
const zero: Point = { x: 0, y: 0, z: 0 };

const inventory: { asset: string; category: string; poses: number; clips: number }[] = [];
const clips = [];
for (const { id, category } of manifest.entries) {
  if (selected.size > 0 && !selected.has(id) && !selected.has(category)) continue;
  const asset = read(join(catalog, folders.get(category)!, id, "🔣️.json")).asset;
  inventory.push({ asset: id, category, poses: asset.poses.length, clips: asset.clips.length });
  for (const clip of asset.clips) {
    const sample = (timeS: number) => evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS, space: "world" });
    const start = sample(0);
    const epsilon = 1 / (8 * clip.fps);
    const previous = clip.loop ? sample(clip.durationS - epsilon) : undefined;
    const wrap = clip.loop ? sample(clip.durationS) : undefined;
    const next = clip.loop ? sample(clip.durationS + epsilon) : undefined;
    let boundaryM = 0, velocityChangeMps = 0;
    let boundaryBone = "", velocityBone = "";
    if (previous && wrap && next) {
      for (const { id: bone } of asset.rig.bones) {
        const centre = wrap.bones[bone].frame.o as Point;
        const left = delta(centre, previous.bones[bone].frame.o);
        const right = delta(next.bones[bone].frame.o, centre);
        const gap = distance(left, zero);
        const speed = distance(left, right) / epsilon;
        if (!Number.isFinite(gap + speed)) throw Error(`Invalid rig coordinates for ${id}/${clip.id}/${bone}`);
        if (gap > boundaryM) { boundaryM = gap; boundaryBone = bone; }
        if (speed > velocityChangeMps) { velocityChangeMps = speed; velocityBone = bone; }
      }
    }
    let keyTravel = { meters: 0, bone: "", timeS: 0 };
    let keyTurn = { degrees: 0, bone: "", timeS: 0 };
    const boundaries = new Set<number>([
      ...clip.keys.map((key: { t: number }) => key.t),
      ...clip.contacts.flatMap((span: { fromS: number; toS: number }) => [span.fromS, span.toS]),
      ...(clip.loop ? [clip.durationS] : []),
    ]);
    for (const timeS of boundaries) {
      if (timeS <= 0) continue;
      const offset = Math.min(epsilon / 32, timeS / 2);
      const left = sample(timeS - offset);
      const right = sample(timeS);
      for (const { id: bone } of asset.rig.bones) {
        const a = left.bones[bone].frame, b = right.bones[bone].frame;
        const meters = distance(a.o, b.o);
        const cosine = (dot(a.u, b.u) + dot(a.v, b.v) + dot(a.w, b.w) - 1) / 2;
        const degrees = Math.acos(Math.max(-1, Math.min(1, cosine))) * 180 / Math.PI;
        if (!Number.isFinite(meters + degrees)) throw Error(`Invalid rig frame for ${id}/${clip.id}/${bone}`);
        if (meters > keyTravel.meters) keyTravel = { meters, bone, timeS };
        if (degrees > keyTurn.degrees) keyTurn = { degrees, bone, timeS };
      }
    }
    const contacts = [];
    for (const span of clip.contacts) {
      const { anchor, fromS, toS } = span;
      const reference = sample(fromS).anchors[anchor];
      if (!reference) continue;
      let horizontalM = 0;
      let minY = reference.at.y, maxY = reference.at.y;
      const steps = Math.max(1, Math.ceil((toS - fromS) * clip.fps));
      for (let frame = 1; frame <= steps; frame++) {
        const nearEnd = Math.max(fromS, toS - 1e-8);
        const state = sample(Math.min(nearEnd, fromS + (toS - fromS) * frame / steps));
        const { at, z } = state.anchors[anchor];
        horizontalM = Math.max(horizontalM, Math.hypot(at.x - reference.at.x, z - reference.z));
        minY = Math.min(minY, at.y);
        maxY = Math.max(maxY, at.y);
      }
      contacts.push({ anchor, fromS, toS, kind: reference.anchor.kind, support: reference.anchor.support, horizontalM, minY, maxY });
    }
    clips.push({
      asset: id, category, clip: clip.id, loop: clip.loop, rootMotion: clip.rootMotion,
      seconds: clip.durationS, fps: clip.fps, keys: clip.keys.length,
      cycleAdvanceM: wrap ? wrap.root.x - start.root.x : 0,
      boundaryM, boundaryBone, velocityChangeMps, velocityBone, keyTravel, keyTurn, contacts,
    });
  }
  if (inventory.length % 50 === 0) console.error(`Sampled ${inventory.length} assets`);
}

mkdirSync(dirname(target), { recursive: true });
const filename = process.argv[2] === undefined ? target : join(dirname(target), process.argv[2]!.split(/[\\/]/u).at(-1)!);
writeFileSync(filename, JSON.stringify({ inventory, clips }, null, 2));
console.log(`Sampled ${inventory.length} assets and ${clips.length} clips. Metrics written to ${filename}`);
