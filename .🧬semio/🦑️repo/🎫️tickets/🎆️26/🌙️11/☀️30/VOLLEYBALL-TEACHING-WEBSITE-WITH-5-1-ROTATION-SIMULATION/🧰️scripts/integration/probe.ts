import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const id = process.argv[2]!;
const a = JSON.parse(readFileSync(`/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/${id}/🔣️.json`, "utf8")).asset;
console.log(Object.keys(a));
const clip = a.clips.find((c: any) => c.id === process.argv[3])!;
console.log(JSON.stringify({ ...clip, tracks: undefined, keys: undefined }).slice(0, 1500));
const s = evaluate(a, { kind: "clip", clip: clip.id, timeS: 0.5 } as any) as any;
console.log(Object.keys(s), Object.keys(s.bones).slice(0, 5), JSON.stringify(s.bones.pelvis).slice(0, 600), JSON.stringify(s.anchors["contact-hands"] ?? Object.values(s.anchors)[0]));
