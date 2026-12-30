/** 🧱 Checks the extracted, world-space rectangular column mesh before publication. */
export function validRectangularColumnPreview(mesh: { positions: readonly (readonly number[])[]; indices: readonly number[] } | null | undefined): boolean {
  if (!mesh || !mesh.indices.length || mesh.indices.length % 3 || mesh.indices.length > 4096) return false;
  const points = new Set<string>();
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const triangle: number[][] = [];
    for (let j = 0; j < 3; j++) {
      const index = mesh.indices[i + j];
      if (!Number.isSafeInteger(index) || index! < 0 || index! >= mesh.positions.length) return false;
      const point = mesh.positions[index!];
      if (!point || point.length !== 3 || !point.every(Number.isFinite)) return false;
      points.add(point.join(","));
      if (points.size > 8) return false;
      triangle.push([...point]);
    }
    const [a, b, c] = triangle;
    const u = b!.map((n, k) => n - a![k]!), v = c!.map((n, k) => n - a![k]!);
    const scale = Math.max(...u.map(Math.abs), ...v.map(Math.abs));
    if (!Number.isFinite(scale) || scale === 0) return false;
    const x = u.map(n => n / scale), y = v.map(n => n / scale);
    const cross = [x[1]! * y[2]! - x[2]! * y[1]!, x[2]! * y[0]! - x[0]! * y[2]!, x[0]! * y[1]! - x[1]! * y[0]!];
    if (!cross.every(Number.isFinite) || cross.every(n => n === 0)) return false;
  }
  return points.size === 8;
}
