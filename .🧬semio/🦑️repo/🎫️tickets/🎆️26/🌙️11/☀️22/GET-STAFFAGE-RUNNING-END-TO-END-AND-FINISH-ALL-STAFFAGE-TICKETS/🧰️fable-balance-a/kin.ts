/** 🔬️ A diagnosis, never a write: `bun kin.ts <file.json> <clip id> <from s> <to s> <count> <name>…` evaluates the clip at evenly spaced times of the window and prints per time the contacts, the root in millimetres, for every named anchor its world place in millimetres, for every named bone its angle offset in degrees (`<bone>.dx` or `<bone>.dy` its translation in millimetres), and with the name `force` the horizontal and vertical d'Alembert sums, the active reactions and the force residual, with the name `residual` all six residuals, the sideways place of the centre of mass and the full reactions, with the name `parts` the seven largest horizontal d'Alembert forces by bone.
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/profile.ts — the forces alone */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [file, clip, from, to, count, ...names] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
for (let i = 0; i < Number(count); i++) {
  const timeS = Number(from) + ((Number(to) - Number(from)) * i) / Math.max(1, Number(count) - 1);
  const state = evaluate(asset, { kind: "clip", clip, timeS } as any) as any;
  const cells = names.map((name) => {
    if (name === "force") {
      const s = solveStructure(state) as any;
      const sum = (axis: "fxN" | "fyN") => s.inertialForces.reduce((total: number, f: any) => total + f[axis], 0).toFixed(0);
      return `inertia ${sum("fxN")},${sum("fyN")} ${s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ")} res ${s.residual.fxN.toFixed(1)},${s.residual.fyN.toFixed(1)}`;
    }
    if (name === "residual") {
      const s = solveStructure(state) as any;
      return `residual f ${[s.residual.fxN, s.residual.fyN, s.residual.fzN].map((v: number) => v.toExponential(1)).join(",")} m ${[s.residual.mxNm, s.residual.myNm, s.residual.mzNm].map((v: number) => v.toExponential(1)).join(",")} com z ${(s.centreOfMass.z * 1000).toFixed(2)} ${s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} z ${(r.z * 1000).toFixed(1)} f ${r.fxN.toFixed(0)},${r.fyN.toFixed(0)},${r.fzN.toFixed(0)} m ${r.mxNm.toFixed(2)},${r.myNm.toFixed(2)},${r.mzNm.toFixed(2)}`).join(" ")}${s.notes.some((note: any) => note.en.startsWith("Unbalanced")) ? " UNBALANCED" : ""}`;
    }
    if (name === "parts") return asset.rig.bones.filter((bone: any) => bone.mass?.kg > 0).map((bone: any) => ({ id: bone.id, kg: bone.mass.kg, a: state.kinematics.segmentAccelerations[bone.id] ?? { x: 0, y: 0 } })).toSorted((a: any, b: any) => Math.abs(b.kg * b.a.x) - Math.abs(a.kg * a.a.x)).slice(0, 8).map((part: any) => `${part.id} ${part.kg.toFixed(1)}kg ${(-part.kg * part.a.x).toFixed(0)}/${(-part.kg * part.a.y).toFixed(0)}`).join(" ");
    if (state.anchors[name] !== undefined) return `${name} ${(state.anchors[name].at.x * 1000).toFixed(2)},${(state.anchors[name].at.y * 1000).toFixed(2)}`;
    const [bone, channel] = name.split(".");
    const offset = state.bones[bone!].offset;
    return channel === undefined ? `${bone} ${offset.angleDeg.toFixed(3)}` : `${name} ${(offset[channel] * 1000).toFixed(2)}`;
  });
  console.log(`${timeS.toFixed(4)} [${state.contacts.join(" ")}] root ${(state.root.x * 1000).toFixed(2)},${(state.root.y * 1000).toFixed(2)} | ${cells.join(" | ")}`);
}
