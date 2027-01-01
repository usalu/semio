/** 💰️ Measure and fit a scene's geometric detail before assembling its meshes. */
import type { Operation, Quality, Solid } from "../../🧬️schema/🟦️.ts";
import { identity4, type M4 } from "../../🧮️math/🟦️.ts";
import { Pace, silentOperation } from "../../⏱️operation/🟦️.ts";
import type { Geometry } from "../🧱️builder/🟦️.ts";
import { tessellateWithin } from "../🎯️deviation/🟦️.ts";
import { tessellateSolid } from "../🧱️solid/🟦️.ts";
import { simplifyBudgetPolyhedron } from "./🪨️polyhedron/🟦️.ts";

export type TriangleBudget = Readonly<{ triangles: number; withinM: number }>;
export type Meshing = Readonly<{
  triangles: number;
  mesh: (solid: Solid, extra?: M4, operation?: Operation) => Geometry;
}>;

const refinements = 8;
const yieldToLoop = () => new Promise<void>(resolve => setTimeout(resolve, 0));

/** 🔺️ Keep fitting quality when possible, then try increasing visible tolerance without dropping solids. */
export async function meshingWithin(solids: readonly Solid[], quality: Quality, budget: TriangleBudget, operation: Operation = silentOperation): Promise<Meshing> {
  if (!Number.isSafeInteger(budget.triangles) || budget.triangles < 0 || !Number.isFinite(budget.withinM) || budget.withinM <= 0) {
    throw new RangeError("Invalid triangle budget");
  }
  const pace = new Pace(operation);
  const quiet: Operation = { report: () => {}, cancelled: () => operation.cancelled() };
  const requested: Meshing["mesh"] = (solid, extra, control) => tessellateSolid(solid, quality, extra, control);
  const atDeviation = (withinM: number): Meshing["mesh"] => (solid, extra = identity4(), control = silentOperation) => {
    const work = new Pace(control);
    work.check();
    const mesh = solid.kind === "polyhedron"
      ? tessellateSolid(simplifyBudgetPolyhedron(solid, withinM, control), quality, extra, control)
      : tessellateWithin(solid, withinM, extra);
    work.check();
    return mesh;
  };
  const instances = solids.map(solid => ({ solid: { ...solid, repeat: undefined }, copies: (solid.repeat?.count ?? 1) * (solid.shell === undefined ? 1 : 2) }));
  let turnStart = Date.now();
  const count = async (mesh: Meshing["mesh"], pass: number, ceiling = Infinity): Promise<number> => {
    let triangles = 0;
    for (const [index, { solid, copies }] of instances.entries()) {
      pace.step((pass + index / instances.length) / (refinements + 2));
      triangles += mesh(solid, undefined, quiet).indices.length / 3 * copies;
      if (triangles > ceiling) break;
      if (Date.now() - turnStart >= 12) {
        await yieldToLoop();
        turnStart = Date.now();
        pace.check();
      }
    }
    return triangles;
  };

  pace.check();
  const adjustable = solids.some(solid => solid.kind !== "box" && (solid.kind !== "polyhedron" || solid.triangles.length >= 6));
  const original = await count(requested, 0, adjustable ? budget.triangles : Infinity);
  let best: Meshing = { mesh: requested, triangles: original };
  if (original > budget.triangles && adjustable) {
    best = { mesh: requested, triangles: Infinity };
    for (let pass = 1; pass <= refinements; pass++) {
      const withinM = budget.withinM * 2 ** (pass - 1);
      if (!Number.isFinite(withinM)) break;
      const mesh = atDeviation(withinM);
      const triangles = await count(mesh, pass, best.triangles);
      if (triangles < best.triangles) best = { mesh, triangles };
      if (best.triangles <= budget.triangles) break;
    }
    if (original <= best.triangles) {
      const triangles = await count(requested, refinements + 1, best.triangles);
      if (triangles <= best.triangles) best = { mesh: requested, triangles };
    }
  }
  pace.step(1);
  return best;
}
