import { readFile } from "node:fs/promises";
import { Quaternion, Vector3 } from "three";
const { stock, pilot, tap, expected } = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/tap-engagement.json", "utf8"));
const eq = (a, b) => { if (Math.abs(a - b) > 1e-12) throw Error(`reference mismatch: ${a} vs ${b}`); };
const top = stock.origin[2] + stock.dimensions[2] - tap.leadLength;
const bottom = stock.origin[2] + stock.dimensions[2] - tap.strokeDepth;
eq(top, expected.engagementTop);
eq(bottom, expected.engagementBottom);
eq(top - bottom, expected.fullThreadDepth);
eq((top - bottom) / tap.pitch, expected.fullTurns);
const origin = new Vector3(pilot.center[0], pilot.center[1], top);
const axis = new Vector3(0, 0, 1);
const radial = new Vector3(tap.minorRadius, 0, 0);
for (let turn = 0; turn <= expected.fullTurns; turn++) {
  const rotation = new Quaternion().setFromAxisAngle(axis, 2 * Math.PI * turn);
  const p = radial.clone().applyQuaternion(rotation).add(origin).addScaledVector(axis, -tap.pitch * turn);
  eq(Math.hypot(p.x - pilot.center[0], p.y - pilot.center[1]), pilot.radius);
  eq(p.z, top - tap.pitch * turn);
}
console.log("Three.js independently confirms pilot helix radii, full turns and engagement bounds");
