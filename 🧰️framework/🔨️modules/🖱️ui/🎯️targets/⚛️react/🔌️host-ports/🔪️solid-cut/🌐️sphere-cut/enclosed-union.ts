import { generateSphereCavityStock, type SphereCavityResult, type SphereCutResult, type SphereCutSphere } from "./🟦️.ts";
import { generateSphereUnionBoundary, type SphereUnionProgress } from "./sphere-union.ts";

/** 🫧 Removes the certified union of two intersecting balls within a separate enclosing stock shell. */
export function* generateEnclosedSphereUnion(stock: SphereCutSphere, cutters: readonly [SphereCutSphere, SphereCutSphere], options: { stockMaxAngle: number; cavityMaxAngle: number; maxTriangles: number; maxChecks?: number }): Generator<SphereUnionProgress, EnclosedSphereUnion, void> {
  stock = { center: [...stock.center], radius: stock.radius };
  const [first, second] = cutters.map(({ center, radius }): SphereCutSphere => ({ center: [...center], radius }));
  const { stockMaxAngle, cavityMaxAngle, maxTriangles } = options;
  const shell = generateSphereCavityStock(stock, [first!, second!], { maxAngle: stockMaxAngle, maxTriangles });
  let outer = shell.next();
  while (outer.done !== true) {
    yield { phase: "patches", completed: outer.value.completedRings, total: 2 * outer.value.totalRings };
    outer = shell.next();
  }
  const result = outer.value;
  const union = generateSphereUnionBoundary(first!, second!, {
    maxAngle: cavityMaxAngle,
    maxTriangles: maxTriangles - result.subjectIndices.length / 3,
    maxChecks: options.maxChecks ?? 2_000_000,
  }, result.origin);
  let inner = union.next();
  while (inner.done !== true) {
    const step = inner.value;
    yield step.phase === "patches" ? { ...step, completed: step.completed + step.total, total: 2 * step.total } : step;
    inner = union.next();
  }
  const boundary = inner.value;
  const offset = result.positions.length / 3;
  const roundoff = Math.sqrt(3) * (stock.radius * 2 ** -23 + 2 ** -149);
  const interior = stock.radius * Math.cos(2 * result.sampling.maxAngle) - roundoff;
  for (let i = 0; i < boundary.positions.length; i += 3) {
    const [x, y, z] = [boundary.positions[i]!, boundary.positions[i + 1]!, boundary.positions[i + 2]!];
    if (!(Math.hypot(x, y, z) < interior)) throw new RangeError("Rounded cavity exceeds enclosed stock clearance");
    result.positions.push(x, y, z);
  }
  const cutterIndices = boundary.sphereIndices.map((surface) => {
    const inward: number[] = [];
    for (let i = 0; i < surface.length; i += 3) inward.push(offset + surface[i]!, offset + surface[i + 2]!, offset + surface[i + 1]!);
    return inward;
  });
  return {
    ...result, cutterIndices, cavityRim: boundary.rim,
    sampling: { ...result.sampling, maxAngle: Math.max(result.sampling.maxAngle, boundary.sampling.maxAngle) },
  };
}

type EnclosedSphereUnion = Omit<SphereCavityResult, "cutterIndices"> & {
  cutterIndices: number[][];
  cavityRim: SphereCutResult["rim"];
};
