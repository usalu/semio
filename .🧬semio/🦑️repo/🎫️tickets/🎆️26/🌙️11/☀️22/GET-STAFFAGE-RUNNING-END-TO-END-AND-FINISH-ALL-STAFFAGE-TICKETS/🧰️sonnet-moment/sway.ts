/** ⚖️ The centre-of-mass keyer of the sideways channel: `sway.ts <asset id> [--clip <id>] [--limit 0.2] [--hips thigh-l,thigh-r] [--feet foot-l,foot-r] [--samples 9] [--write]`.
 * Opens `swayMinM`/`swayMaxM` on the root joint (the pelvis), and at every key of the clip (or every clip) finds the pelvis shift `dz` that puts the centre of mass over the force-weighted place of the active contacts, while the hips abduct (`abductionDeg` of the thigh) and the feet roll back (`twistDeg` of the foot) so every foot stands where and how it stood. Prints the moment residual per clip before and after at the balance instants; `--write` writes the asset.
 * @see S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts — `measureClips` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles, writeJsonAtomic } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { measureClips } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { clip: { type: "string" }, limit: { type: "string", default: "0.2" }, hips: { type: "string", default: "thigh-l,thigh-r" }, feet: { type: "string", default: "foot-l,foot-r" }, samples: { type: "string", default: "9" }, write: { type: "boolean", default: false } } });
const id = positionals[0]!;
const entry = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((candidate) => candidate.folder === id)!;
const doc = JSON.parse(readFileSync(entry.path, "utf8")) as { asset: any };
const asset = doc.asset as Asset & { clips: any[]; rig: any };
const hips = values.hips!.split(","), feet = values.feet!.split(",");
const limit = Number(values.limit);
const root = asset.rig.bones.find((bone: any) => bone.id === asset.rig.root);
root.joint.swayMinM = -limit;
root.joint.swayMaxM = limit;

const measure = (label: string): void => {
  for (const row of measureClips(asset as Asset, Number(values.samples))) console.log(`${label} ${row.clip}: ${row.failing}/${row.instants} over tolerance, worst ${row.worst ? `${row.worst.normNm.toFixed(1)} N·m (x ${row.worst.mxNm.toFixed(1)}, z ${row.worst.mzNm.toFixed(1)}) at ${row.worst.timeS.toFixed(3)} s` : "none"}, causes lateral ${row.causes.lateral} along ${row.causes.along} polygon ${row.causes.polygon}`);
};
measure("before");

const secant = (f: (x: number) => number, x0: number, step: number, rounds = 4): number => {
  let [a, fa, b] = [x0, f(x0), x0 + step];
  let fb = f(b);
  for (let i = 0; i < rounds && Math.abs(fb) > 1e-7 && fb !== fa; i++) {
    const c = b - (fb * (b - a)) / (fb - fa);
    [a, fa, b, fb] = [b, fb, c, f(c)];
  }
  return Math.abs(fb) <= Math.abs(fa) ? b : a;
};

for (const clip of asset.clips.filter((candidate) => values.clip === undefined || candidate.id === values.clip)) {
  const keys = clip.loop ? clip.keys.slice(0, -1) : clip.keys;
  for (const key of keys) {
    const set = (dz: number, phi: number[], psi: number[]): void => {
      key.bones[asset.rig.root] = { ...(key.bones[asset.rig.root] ?? {}), dz };
      hips.forEach((hip, i) => (key.bones[hip] = { ...(key.bones[hip] ?? {}), abductionDeg: phi[i]! }));
      feet.forEach((foot, i) => (key.bones[foot] = { ...(key.bones[foot] ?? {}), twistDeg: psi[i]! }));
    };
    const read = () => evaluate(asset as Asset, { kind: "clip", clip: clip.id, timeS: key.t });
    set(0, hips.map(() => 0), feet.map(() => 0));
    const at0 = read();
    const z0 = feet.map((foot) => at0.bones[foot]!.frame.o.z);
    const w0 = feet.map((foot) => at0.bones[foot]!.frame.w.y);
    const first = solveStructure(at0);
    const active = first.reactions.filter((reaction) => reaction.active && reaction.fyN > 0);
    if (active.length === 0) continue;
    const weight = active.reduce((sum, reaction) => sum + reaction.fyN, 0);
    const target = active.reduce((sum, reaction) => sum + reaction.fyN * reaction.z, 0) / weight;
    const legs = (dz: number): { phi: number[]; psi: number[] } => {
      const phi = hips.map(() => 0), psi = feet.map(() => 0);
      for (let round = 0; round < 2; round++)
        hips.forEach((_, i) => {
          phi[i] = secant((x) => { phi[i] = x; set(dz, phi, psi); return read().bones[feet[i]!]!.frame.o.z - z0[i]!; }, phi[i]!, 1);
          psi[i] = secant((x) => { psi[i] = x; set(dz, phi, psi); return read().bones[feet[i]!]!.frame.w.y - w0[i]!; }, psi[i]!, 1);
        });
      return { phi, psi };
    };
    const comOf = (dz: number): number => {
      const { phi, psi } = legs(dz);
      set(dz, phi, psi);
      return solveStructure(read()).centreOfMass.z - target;
    };
    const dz = Math.max(-limit, Math.min(limit, secant(comOf, 0, 0.02, 3)));
    const { phi, psi } = legs(dz);
    set(dz, phi, psi);
    console.log(`${clip.id}@${key.t.toFixed(3)} dz ${(dz * 1000).toFixed(1)} mm, hips ${phi.map((x) => x.toFixed(2)).join("/")}°, feet ${psi.map((x) => x.toFixed(2)).join("/")}°`);
  }
  if (clip.loop) {
    const last = clip.keys[clip.keys.length - 1], head = clip.keys[0];
    for (const bone of [asset.rig.root, ...hips, ...feet]) last.bones[bone] = { ...(last.bones[bone] ?? {}), ...Object.fromEntries(["dz", "abductionDeg", "twistDeg"].filter((field) => head.bones[bone]?.[field] !== undefined).map((field) => [field, head.bones[bone][field]])) };
  }
}
measure("after");
if (values.write) await writeJsonAtomic(entry.path, doc);
