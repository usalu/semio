/** 🧪️ Probe: rest frames of the rigged figure, the sign of the finger joint and the reach of the arm. bun probe-rig.ts */
import { framesOf, at } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { buildFigure } from "./figure.ts";
const a = (await buildFigure()).asset;
const root = { x: 0, y: 0, angleDeg: 0 };
const f = (v: number[]) => v.map((x) => x.toFixed(3).padStart(7)).join("");
const show = (label: string, off: any) => { const { frames } = framesOf(a, off, root); console.log(label); for (const id of ["hip-yaw", "pelvis", "chest", "head", "upper-arm-l", "upper-arm-r", "forearm-r", "hand-r", "fingers-r", "thigh-l", "shank-l", "foot-l", "toe-l"]) console.log(" ", id.padEnd(12), "o", f(frames[id]!.o), " u", f(frames[id]!.u), " v", f(frames[id]!.v), " w", f(frames[id]!.w)); return frames; };
const rest = show("rest", {});
show("lift 1, shift 0.5, side 0.3, yaw 90", { "hip-lift": { dy: 1 }, "hip-shift": { dx: 0.5 }, "hip-side": { dx: 0.3 }, "hip-yaw": { abductionDeg: 90 } });
for (const deg of [-40, 0, 40]) { const { frames } = framesOf(a, { "fingers-r": { angleDeg: deg } }, root); const b = a.rig.bones.find((x: any) => x.id === "fingers-r"); const tip = at(frames["fingers-r"]!, [b.lengthM, 0, 0]); const h = frames["hand-r"]!; const d = [tip[0] - h.o[0], tip[1] - h.o[1], tip[2] - h.o[2]]; console.log("fingers-r", deg, "tip along hand u", (d[0] * h.u[0] + d[1] * h.u[1] + d[2] * h.u[2]).toFixed(3), "along w", (d[0] * h.w[0] + d[1] * h.w[1] + d[2] * h.w[2]).toFixed(3)); }
console.log("bones", a.rig.bones.map((b: any) => b.id).join(" "));
console.log("arm", ["upper-arm-r", "forearm-r"].map((id) => a.rig.bones.find((b: any) => b.id === id).lengthM), a.anchors.find((x: any) => x.id === "grip-r"));
console.log("shoulder half width", rest["upper-arm-l"]!.o, "contact", a.anchors.find((x: any) => x.id === "contact-l"), a.anchors.find((x: any) => x.id === "heel-l"));
