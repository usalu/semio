import { readFile } from "node:fs/promises";
import { CylinderGeometry, Vector3 } from "three";
const { stock, tool, expected } = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/annular-drilling.json", "utf8"));
function volume(r) {
  const mesh = new CylinderGeometry(r, r, stock.height, 4096), p = mesh.attributes.position, ix = mesh.index;
  let result = 0;
  for (let i = 0; i < ix.count; i += 3) {
    const a = new Vector3().fromBufferAttribute(p, ix.getX(i));
    const b = new Vector3().fromBufferAttribute(p, ix.getX(i + 1));
    const c = new Vector3().fromBufferAttribute(p, ix.getX(i + 2));
    result += a.dot(b.cross(c)) / 6;
  }
  mesh.dispose();
  return Math.abs(result);
}
const inner = tool.outerRadius - tool.wallThickness, core = volume(inner), outerCut = volume(tool.outerRadius);
for (const [actual, target] of [[inner, expected.innerRadius], [core, expected.coreVolume], [outerCut - core, expected.removedVolume], [stock.width * stock.depth * stock.height - outerCut, expected.outerVolume]]) {
  if (Math.abs(actual - target) > 1e-5 * Math.abs(target)) throw Error(`annular fixture mismatch: ${actual} vs ${target}`);
}
console.log("Three.js independently confirms annular, retained core, and outer-piece volumes");
