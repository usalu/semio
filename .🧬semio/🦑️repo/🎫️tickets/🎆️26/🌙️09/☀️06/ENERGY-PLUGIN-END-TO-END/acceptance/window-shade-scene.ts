/** 🪟 Reads the existing world host shade meshes and their unpickable instances. */
export function windowShadeScene(meshes: unknown, instances: unknown): Record<string, number[]> | null {
  if (!Array.isArray(meshes) || !Array.isArray(instances)) return null;
  const shades: Record<string, number[]> = {};
  for (const mesh of meshes) {
    if (typeof mesh?.id !== "string" || !mesh.id.startsWith("energy-window-shade-")) continue;
    const positions = mesh.data?.positions, matches = instances.filter(instance => instance?.meshId === mesh.id);
    if (shades[mesh.id] || !Array.isArray(positions) || positions.length !== 18 || !positions.every(Number.isFinite)
      || matches.length !== 1 || matches[0].disabled !== true) return null;
    shades[mesh.id] = positions;
  }
  return shades;
}

/** 📏 Requires both distinct, parallel projection edges of the triangulated shade. */
export function hasProjectionEdges(positions: number[], depth: number): boolean {
  const points: number[][] = [];
  for (let i = 0; i < positions.length; i += 3) {
    const point = positions.slice(i, i + 3);
    if (!points.some(other => other.every((value, axis) => Math.abs(value - point[axis]!) < 1e-8))) points.push(point);
  }
  if (points.length !== 4) return false;
  const distance = (a: number[], b: number[]) => Math.hypot(...a.map((value, axis) => value - b[axis]!));
  for (let a = 0; a < 4; a++) for (let b = a + 1; b < 4; b++) {
    const remaining = [0, 1, 2, 3].filter(index => index !== a && index !== b);
    const [c, d] = remaining.map(index => points[index]!);
    const first = points[a]!, second = points[b]!;
    if (Math.abs(distance(first, second) - depth) > 1e-5 || Math.abs(distance(c!, d!) - depth) > 1e-5) continue;
    const vector = second.map((value, axis) => value - first[axis]!);
    if ([1, -1].some(sign => vector.every((value, axis) => Math.abs(value - sign * (d![axis]! - c![axis]!)) < 1e-5))) return true;
  }
  return false;
}
