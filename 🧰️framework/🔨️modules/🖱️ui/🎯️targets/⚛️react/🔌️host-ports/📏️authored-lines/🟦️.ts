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
