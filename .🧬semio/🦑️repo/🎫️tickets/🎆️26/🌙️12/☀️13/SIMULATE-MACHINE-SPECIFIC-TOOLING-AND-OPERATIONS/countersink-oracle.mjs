import { readFile } from "node:fs/promises";
import { CylinderGeometry, Vector3 } from "three";
const path = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/countersink-geometry.json";
const { cases } = JSON.parse(await readFile(path, "utf8"));
function meshVolume(geometry) {
  const p = geometry.attributes.position, ix = geometry.index;
  let volume = 0;
  for (let i = 0; i < ix.count; i += 3) {
    const a = new Vector3().fromBufferAttribute(p, ix.getX(i));
    const b = new Vector3().fromBufferAttribute(p, ix.getX(i + 1));
    const d = new Vector3().fromBufferAttribute(p, ix.getX(i + 2));
    volume += a.dot(b.cross(d)) / 6;
  }
  return Math.abs(volume);
}
for (const c of cases) {
  const top = c.holeDiameter / 2 + c.depth * Math.tan(c.includedAngle / 2);
  const valid = Number.isFinite(top) && c.holeDiameter > 0 && c.depth > 0 && c.includedAngle > 0 && c.includedAngle < Math.PI && top <= c.cutterDiameter / 2;
  if (valid !== (c.valid !== false)) throw Error(c.id + ": validity");
  if (!valid) continue;
  const volume = meshVolume(new CylinderGeometry(top, c.bottomRadius, c.depth, 2048));
  const expectedTool = c.toolVolume ?? c.removedVolume;
  if (Math.abs(volume - expectedTool) / expectedTool > 1e-5) throw Error(c.id + ": tool volume");
  if (c.toolVolume !== undefined) {
    const bore = meshVolume(new CylinderGeometry(c.bottomRadius, c.bottomRadius, c.depth, 2048));
    if (Math.abs(volume - bore - c.removedVolume) / c.removedVolume > 1e-5) throw Error(c.id + ": annular volume");
  }
}
console.log("Three.js agrees with countersink frustum geometry and invalid cases");
