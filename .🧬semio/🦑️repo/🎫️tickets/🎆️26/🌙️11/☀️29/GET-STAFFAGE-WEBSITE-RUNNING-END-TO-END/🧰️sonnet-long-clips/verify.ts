import { readFileSync } from "node:fs";
import { KEY_TOLERANCE, evaluateKeys, kindOf, rotationAngle, type Animation, type ModelDocument } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { frameTimes, modelNodePoseOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { evaluateDrawing } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { catalogAssetsById } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";

const [assetId, clipId, file] = process.argv.slice(2) as [string, string, string];
const asset = (await catalogAssetsById([assetId])).get(assetId)!;
const clip = asset.clips.find((c) => c.id === clipId)!;
const document = JSON.parse(readFileSync(file, "utf8")) as ModelDocument;
const animation = document.animations.find((a) => a.id === clipId) as Animation;
const nodes = new Map(document.nodes.map((n) => [n.id, n]));
type Entry = { times: number[]; values: number[]; options: ReturnType<typeof kindOf> & { interpolation: "linear" | "step" } };
const entries = new Map<string, Entry>();
for (const track of animation.tracks) if ("node" in track.target) entries.set(`${track.target.node}/${track.target.path}`, { times: track.keys.map((k) => animation.times[k]!), values: [...track.values], options: { ...kindOf(track), interpolation: track.interpolation } });
const bones = asset.rig.bones.map((b) => b.id);
let translation = 0, rotation = 0, frames = 0;
const times = frameTimes(clip, clip.fps);
for (const timeS of times) {
  const locals = modelNodePoseOf(evaluateDrawing(asset, { kind: "clip", clip: clipId, timeS }));
  for (const bone of bones) {
    const want = locals[bone]!;
    const t = entries.get(`${bone}/translation`);
    const r = entries.get(`${bone}/rotation`);
    const gotT = t ? evaluateKeys(t.times, t.values, t.options, timeS) : (nodes.get(bone)!.translation as number[]);
    const gotR = r ? evaluateKeys(r.times, r.values, r.options, timeS) : (nodes.get(bone)!.rotation as number[]);
    translation = Math.max(translation, ...want.translation.map((v, c) => Math.abs(v - gotT[c]!)));
    rotation = Math.max(rotation, rotationAngle(gotR, want.rotation));
  }
  frames += 1;
}
const keys = animation.tracks.map((t) => t.keys.length);
console.log(JSON.stringify({ assetId, clipId, frames, bones: bones.length, tracks: animation.tracks.length, timeTable: animation.times.length, totalKeys: keys.reduce((a, b) => a + b, 0), worstTranslationM: translation, worstRotationRad: rotation, toleranceVector: KEY_TOLERANCE.vector, toleranceRotation: KEY_TOLERANCE.rotation, withinTranslation: translation <= KEY_TOLERANCE.vector, withinRotation: rotation <= KEY_TOLERANCE.rotation }));
