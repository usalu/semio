/** 🌐 Authorizes an authored cap in its directly represented IFC4.3 world frame. */
import { IfcGeometryGraph, ifcAggregate, ifcMultiply, ifcText, ifcTransform } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { parseIfc4x3Step, type IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import { ifcIsSubtype } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import type { IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import { readIfcAxisAlignedAdvancedCap } from "./ifc-axis-aligned-advanced-cap.ts";

type Point = readonly [number, number, number];

function capNormal(a: Point, b: Point, c: Point): Point {
  const edges = [b[0] - a[0], b[1] - a[1], b[2] - a[2], c[0] - a[0], c[1] - a[1], c[2] - a[2]];
  const scale = Math.max(...edges.map(Math.abs));
  if (!(scale > 0) || !Number.isFinite(scale)) throw Error("ifc.brep.cap-placement");
  const [ux, uy, uz, vx, vy, vz] = edges.map(value => value / scale) as [number,number,number,number,number,number];
  return [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
}

type Options = { signal: AbortSignal; current: () => void; progress?: IfcIoControl["progress"] };

/** 🧭 Resolves one authored face as neutral diagnostic geometry without admitting its shell. */
export async function readIfcAuthoredCapWorld(source: string, productId: bigint, faceId: bigint, options: Options) {
  const { signal, current, progress } = options;
  const guard = () => { signal.throwIfAborted(); current(); };
  guard();
  if (source.length > 250000 || new TextEncoder().encode(source).length > 250000 || productId <= 0n || faceId <= 0n) {
    throw Error("ifc.brep.cap-input");
  }
  const control: IfcIoControl = {
    signal, batchSize: 128,
    progress: update => { guard(); progress?.(update); guard(); },
  };
  const snapshot = await parseIfc4x3Step(source, control);
  guard();
  const result = await IfcGeometryGraph.capture(snapshot, control);
  guard();
  const graph = result.artifact;
  if (!graph) throw Error("ifc.brep.cap-source");
  const linked = (value: IfcValue | undefined, type: string, count: number) => {
    const entity = graph.ref(value);
    if (entity.name !== type || entity.args.length !== count || entity.complex?.length) throw Error("ifc.brep.cap-owner");
    return entity;
  };
  const product = graph.lookup(productId);
  if (!product || !ifcIsSubtype(product.name, "IFCPRODUCT") || product.complex?.length || graph.hasOpening(productId)) {
    throw Error("ifc.brep.cap-owner");
  }
  const local = linked(product.args[5], "IFCLOCALPLACEMENT", 2);
  linked(local.args[1], "IFCAXIS2PLACEMENT3D", 3);
  const shape = linked(product.args[6], "IFCPRODUCTDEFINITIONSHAPE", 3);
  const representations = ifcAggregate(shape.args[2]);
  if (representations.length !== 1) throw Error("ifc.brep.cap-owner");
  const representation = linked(representations[0], "IFCSHAPEREPRESENTATION", 4);
  const items = ifcAggregate(representation.args[3]);
  if (ifcText(representation.args[1]) !== "Body" || ifcText(representation.args[2]) !== "AdvancedBrep" || items.length !== 1) {
    throw Error("ifc.brep.cap-owner");
  }
  const item = linked(items[0], "IFCADVANCEDBREP", 1);
  const shell = linked(item.args[0], "IFCCLOSEDSHELL", 1);
  const faces = ifcAggregate(shell.args[0]);
  if (faces.length > 64) throw Error("ifc.brep.cap-owner");
  const identity = faces.map(value => linked(value, "IFCADVANCEDFACE", 3).id);
  if (new Set(identity).size !== identity.length || !identity.includes(faceId)) throw Error("ifc.brep.cap-owner");
  for (const id of [productId, item.id, faceId]) {
    if (graph.directStyle(id).kind !== "none" || !graph.indexedColoursFor(id).next().done) throw Error("ifc.brep.cap-style");
  }
  const context = linked(representation.args[0], "IFCGEOMETRICREPRESENTATIONCONTEXT", 6);
  if (context.args[2]?.kind !== "integer" || context.args[2].value !== 3n) throw Error("ifc.brep.cap-context");
  const placementMatrix = await graph.placementAsync(product.args[5], control);
  guard();
  linked(context.args[4], "IFCAXIS2PLACEMENT3D", 3);
  const transform = ifcMultiply(graph.axis(context.args[4]), placementMatrix);
  const [a, b, c, , d, e, f, , g, h, i] = transform;
  const determinant = a * (e * i - f * h) - d * (b * i - c * h) + g * (b * f - c * e);
  if (!transform.every(Number.isFinite) || !(determinant > 0) || !Number.isFinite(determinant)) throw Error("ifc.brep.cap-placement");
  const scale = await graph.lengthScaleAsync(control);
  guard();
  if (!(scale > 0) || !Number.isFinite(scale)) throw Error("ifc.brep.cap-units");
  const cap = readIfcAxisAlignedAdvancedCap(id => graph.lookup(id), faceId);
  const positions = cap.positions.map(point => {
    const moved = ifcTransform(transform, point);
    const world: [number, number, number] = [moved[0] * scale, moved[1] * scale, moved[2] * scale];
    if (!world.every(Number.isFinite)) throw Error("ifc.brep.cap-placement");
    return Object.freeze(world);
  });
  for (const [first, second, third] of cap.triangles) {
    const [nx, ny, nz] = capNormal(cap.positions[first]!, cap.positions[second]!, cap.positions[third]!);
    const [wx, wy, wz] = capNormal(positions[first]!, positions[second]!, positions[third]!);
    const agreement = wx * (a * nx + d * ny + g * nz) +
      wy * (b * nx + e * ny + h * nz) + wz * (c * nx + f * ny + i * nz);
    if (!(agreement > 0) || !Number.isFinite(agreement)) throw Error("ifc.brep.cap-placement");
  }
  guard();
  return Object.freeze({
    product: productId, item: item.id, face: faceId, faceCount: faces.length,
    scale, transform: Object.freeze(transform), style: "diagnostic-neutral" as const,
    positions: Object.freeze(positions), triangles: Object.freeze(cap.triangles.map(triangle => Object.freeze(triangle))),
  });
}
