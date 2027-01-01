/** 📏️ Reads glTF line geometry through the React renderer's Three adapter. */
import type * as THREE from "three";

/** 🔗️ Yields indexed vertex pairs from the exact authored draw ranges. */
export function* authoredLineSegments(line: THREE.Line): Iterable<readonly [number, number]> {
  const geometry = line.geometry;
  const position = geometry.getAttribute("position");
  if (!position) return;
  const index = geometry.getIndex();
  const total = index?.count ?? position.count;
  const range = geometry.drawRange;
  const material = line.material;
  const groups = Array.isArray(material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
  const vertex = (at: number) => index?.getX(at) ?? at;
  for (const group of groups) {
    const paint = Array.isArray(material) ? material[group.materialIndex ?? 0] : material;
    if (!paint?.visible || paint.opacity <= 0) continue;
    const start = Math.max(0, range.start, group.start);
    const end = Math.min(total, range.start + range.count, group.start + group.count);
    if (end - start < 2) continue;
    const stride = ("isLineSegments" in line && line.isLineSegments === true) ? 2 : 1;
    for (let i = start; i + 1 < end; i += stride) yield [vertex(i), vertex(i + 1)];
    if ("isLineLoop" in line && line.isLineLoop === true) yield [vertex(end - 1), vertex(start)];
  }
}

/** 🌐️ Reads both placed endpoints of a finite, nonempty authored segment. */
export function readAuthoredLineSegment(
  positions: THREE.BufferAttribute | THREE.InterleavedBufferAttribute,
  [start, end]: readonly [number, number], matrix: THREE.Matrix4,
  from: THREE.Vector3, to: THREE.Vector3,
): boolean {
  if (!Number.isInteger(start) || !Number.isInteger(end) || start < 0 || end < 0 || start >= positions.count || end >= positions.count || start === end) return false;
  from.fromBufferAttribute(positions, start).applyMatrix4(matrix);
  to.fromBufferAttribute(positions, end).applyMatrix4(matrix);
  return Number.isFinite(from.x) && Number.isFinite(from.y) && Number.isFinite(from.z)
    && Number.isFinite(to.x) && Number.isFinite(to.y) && Number.isFinite(to.z) && !from.equals(to);
}
