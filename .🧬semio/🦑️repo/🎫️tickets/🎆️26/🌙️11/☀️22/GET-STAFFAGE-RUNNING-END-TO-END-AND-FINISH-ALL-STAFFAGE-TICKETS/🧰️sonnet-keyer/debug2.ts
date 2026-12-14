import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
const entry = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((c) => c.folder === "walking-commuter")!;
const asset: any = JSON.parse(readFileSync(entry.path, "utf8")).asset;
const root = asset.rig.bones.find((b: any) => b.id === "pelvis");
root.joint.swayMinM = -0.1; root.joint.swayMaxM = 0.1;
const clip = asset.clips[0];
const key = clip.keys.find((k: any) => Math.abs(k.t - 0.2) < 1e-6);
const own = key.bones;
const orig = { "thigh-l": own["thigh-l"].angleDeg, "shank-l": own["shank-l"].angleDeg, "foot-l": own["foot-l"].angleDeg };
const read = () => { const s = evaluate(asset, { kind: "clip", clip: clip.id, timeS: 0.2 }); const f = s.bones["foot-l"]!.frame, p = s.bones["pelvis"]!.frame; return [f.o.x - p.o.x, f.o.y - p.o.y, f.o.z - p.o.z, f.u.x, f.u.y, f.u.z, f.w.x, f.w.y, f.w.z].map((v) => +v.toFixed(5)); };
const set = (name: string, d: number) => {
  own["thigh-l"].angleDeg = orig["thigh-l"]; own["shank-l"].angleDeg = orig["shank-l"]; own["foot-l"].angleDeg = orig["foot-l"]; own["thigh-l"].abductionDeg = 0; own["foot-l"].twistDeg = 0;
  if (name === "abd") own["thigh-l"].abductionDeg = d; if (name === "hip") own["thigh-l"].angleDeg += d; if (name === "knee") own["shank-l"].angleDeg += d; if (name === "foot") own["foot-l"].angleDeg += d; if (name === "twist") own["foot-l"].twistDeg = d;
};
console.log("base", JSON.stringify(read()));
for (const n of ["abd", "hip", "knee", "foot", "twist"]) { set(n, 1); console.log(n, "+1", JSON.stringify(read())); }
set("none", 0); console.log("again", JSON.stringify(read()));
