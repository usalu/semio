import type { IfcEntity, IfcSnapshot, IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { ifcNumber, ifcReal } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import { captureIfcIoControl, runIfcIoSteps, type IfcIoControl, type IfcIoSteps } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import { IfcGeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { declaredField, entityValues } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/model-fields.ts";
import { LengthUnitWork } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
export type SlabCutTarget = {
  hostId: bigint;
  length: number;
  width: number;
  depth: number;
};
export type SlabCutInsertion = {
  hostId: bigint;
  position: {
    x: number;
    y: number;
  };
  length: number;
  width: number;
  openingGuid: string;
  relationGuid: string;
};
const ref = (id: bigint): IfcValue => ({
    kind: "reference",
    value: id
  }),
  enumValue = (value: string): IfcValue => ({
    kind: "enum",
    value
  }),
  str = (value: string): IfcValue => ({
    kind: "string",
    value
  }),
  agg = (value: IfcValue[]): IfcValue => ({
    kind: "aggregate",
    value
  }),
  idOf = (v: IfcValue | undefined) => v?.kind === "reference" ? v.value : undefined,
  field = (e: IfcEntity, n: string) => declaredField(e, n.toUpperCase()).value;
const guid = /^[0-3][0-9A-Za-z_$]{21}$/,
  maxId = 18446744073709551615n;
type Admitted = SlabCutTarget & {
  placement: bigint;
  context: bigint;
  next: bigint;
  scale: number;
  nativeLength: number;
  nativeWidth: number;
  nativeDepth: number;
};
function* admit(snapshot: IfcSnapshot, hostId: bigint, guids: readonly string[], control: IfcIoControl): IfcIoSteps<Admitted> {
  const schema = snapshot.header.fileSchema;
  if (schema.length !== 1
      || schema[0]?.kind !== "aggregate"
      || schema[0].value.length !== 1
      || schema[0].value[0]?.kind !== "string"
      || schema[0].value[0].value !== "IFC4X3_ADD2"
      || snapshot.entities.length > control.maxEntities!) throw Error("slab-cut.schema");
  const rows = new Map<bigint, IfcEntity>(),
    voids: IfcEntity[] = [];
  let project: IfcEntity | undefined,
    max = 0n;
  for (const row of snapshot.entities) {
    yield;
    if (typeof row.id !== "bigint" || row.id < 1n || row.id > maxId || rows.has(row.id)) throw Error("slab-cut.identity");
    rows.set(row.id, row);
    if (row.id > max) max = row.id;
    if (row.name === "IFCPROJECT") {
      if (project) throw Error("slab-cut.project");
      project = row;
    }
    if (row.name === "IFCRELVOIDSELEMENT") voids.push(row);
    if (row.args[0]?.kind === "string" && guids.includes(row.args[0].value) && ifcIsSubtype(row.name, "IFCROOT")) throw Error("slab-cut.guid");
  }
  if (!project || max + 12n > maxId) throw Error("slab-cut.project");
  const get = (id: bigint | undefined, name: string) => {
    const row = id === undefined ? undefined : rows.get(id);
    if (!row
      || row.name !== name
      || row.complex?.length
      || row.args.length !== ifcAttributeDeclarations(name)?.length) throw Error("slab-cut.unsupported");
    return row;
  };
  for (const row of voids) {
    yield;
    const host = idOf(field(row, "RelatingBuildingElement")),
      opening = idOf(field(row, "RelatedOpeningElement"));
    if (row.complex?.length
      || row.args.length !== ifcAttributeDeclarations("IFCRELVOIDSELEMENT")?.length
      || host === undefined
      || opening === undefined
      || !rows.has(host)
      || !rows.has(opening)) throw Error("slab-cut.void");
    if (host === hostId) throw Error("slab-cut.void");
  }
  const host = get(hostId, "IFCSLAB"),
    placement = get(idOf(field(host, "ObjectPlacement")), "IFCLOCALPLACEMENT");
  if (!(yield* IfcGeometryGraph.placementValiditySteps(snapshot, [ref(placement.id)]))[0]) throw Error("slab-cut.placement");
  const shape = get(idOf(field(host, "Representation")), "IFCPRODUCTDEFINITIONSHAPE"),
    reps = field(shape, "Representations");
  if (reps?.kind !== "aggregate" || reps.value.length !== 1) throw Error("slab-cut.shape");
  const body = get(idOf(reps.value[0]), "IFCSHAPEREPRESENTATION"),
    items = field(body, "Items"),
    identifier = field(body, "RepresentationIdentifier"),
    bodyType = field(body, "RepresentationType");
  if (items?.kind !== "aggregate"
      || items.value.length !== 1
      || identifier?.kind !== "string"
      || identifier.value !== "Body"
      || bodyType?.kind !== "string"
      || bodyType.value !== "SweptSolid") throw Error("slab-cut.body");
  const context = get(idOf(field(body, "ContextOfItems")), "IFCGEOMETRICREPRESENTATIONCONTEXT"),
    contexts = field(project, "RepresentationContexts"),
    contextType = field(context, "ContextType"),
    contextDimension = field(context, "CoordinateSpaceDimension");
  if (contexts?.kind !== "aggregate"
      || contextType?.kind !== "string"
      || contextType.value !== "Model"
      || contextDimension?.kind !== "integer"
      || contextDimension.value !== 3n) throw Error("slab-cut.context");
  let contextCount = 0;
  for (const value of contexts.value) {
    yield;
    if (idOf(value) === context.id) contextCount++;
  }
  if (contextCount !== 1) throw Error("slab-cut.context");
  const solid = get(idOf(items.value[0]), "IFCEXTRUDEDAREASOLID"),
    profile = get(idOf(field(solid, "SweptArea")), "IFCRECTANGLEPROFILEDEF"),
    profileType = field(profile, "ProfileType");
  if (profileType?.kind !== "enum" || profileType.value !== "AREA") throw Error("slab-cut.profile");
  const vector = (v: IfcValue | undefined, name: string, key: string, expected: number[]) => {
    const row = get(idOf(v), name),
      parts = field(row, key);
    if (parts?.kind !== "aggregate" || parts.value.length !== expected.length) return false;
    try {
      return parts.value.every((p, i) => ifcNumber(p) === expected[i]);
    } catch {
      return false;
    }
  };
  const identity = (v: IfcValue | undefined, dim: 2 | 3) => {
    if (v?.kind === "unset") return true;
    const axis = get(idOf(v), dim === 2 ? "IFCAXIS2PLACEMENT2D" : "IFCAXIS2PLACEMENT3D");
    if (!vector(field(axis, "Location"), "IFCCARTESIANPOINT", "Coordinates", dim === 2 ? [0, 0] : [0, 0, 0])) return false;
    const dir = field(axis, "RefDirection");
    if (dim === 3) {
      const z = field(axis, "Axis");
      if (z?.kind === "unset" !== (dir?.kind === "unset")
      || z?.kind !== "unset" && !vector(z, "IFCDIRECTION", "DirectionRatios", [0, 0, 1])) return false;
    }
    return dir?.kind === "unset" || vector(dir, "IFCDIRECTION", "DirectionRatios", dim === 2 ? [1, 0] : [1, 0, 0]);
  };
  if (!identity(field(profile, "Position"), 2)
      || !identity(field(solid, "Position"), 3)
      || !vector(field(solid, "ExtrudedDirection"), "IFCDIRECTION", "DirectionRatios", [0, 0, 1])) throw Error("slab-cut.alignment");
  const l = ifcNumber(field(profile, "XDim")),
    w = ifcNumber(field(profile, "YDim")),
    d = ifcNumber(field(solid, "Depth"));
  if ([l, w, d].some(v => !Number.isFinite(v) || v <= 0)) throw Error("slab-cut.dimension");
  const expected = new Map([[shape.id, host.id], [body.id, shape.id], [solid.id, body.id], [profile.id, solid.id]]),
    counts = new Map<bigint, number>();
  let values = 0;
  for (const row of snapshot.entities) for (const value of entityValues(row)) {
    yield;
    if (++values > control.maxValues!) throw Error("slab-cut.value-limit");
    if (value.kind === "reference" && expected.has(value.value)) {
      if (expected.get(value.value) !== row.id) throw Error("slab-cut.shared");
      counts.set(value.value, (counts.get(value.value) ?? 0) + 1);
    }
  }
  for (const id of expected.keys()) if (counts.get(id) !== 1) throw Error("slab-cut.shared");
  const graph = new Ifc4GeometryGraph(snapshot),
    work = new LengthUnitWork(project.id, 0n);
  let unit = work.advance(graph, 0n, 512);
  try {
    while (unit.status === "pending") {
      yield;
      unit = work.advance(graph, 0n, 512);
    }
  } finally {
    while (!work.close(512)) yield;
  }
  if (unit.status !== "resolved" || !Number.isFinite(unit.metresPerUnit) || unit.metresPerUnit <= 0) throw Error("slab-cut.unit");
  const scale = unit.metresPerUnit,
    length = l * scale,
    width = w * scale,
    depth = d * scale;
  if ([length, width, depth].some(v => !Number.isFinite(v) || v <= 0)) throw Error("slab-cut.dimension");
  return {
    hostId,
    length,
    width,
    depth,
    placement: placement.id,
    context: context.id,
    next: max + 1n,
    scale,
    nativeLength: l,
    nativeWidth: w,
    nativeDepth: d
  };
}
/** 🔎 Inspect an exclusively owned rectangular slab cut target. */
export async function inspectIfc4x3RectangularSlabCutTarget(snapshot: IfcSnapshot, input: {
  hostId: bigint;
}, source: IfcIoControl = {}): Promise<SlabCutTarget> {
  if (typeof input?.hostId !== "bigint" || input.hostId < 1n) throw Error("slab-cut.input");
  const t = await runIfcIoSteps(admit(snapshot, input.hostId, [], captureIfcIoControl(source)), source, "slab-cut-admission");
  return {
    hostId: t.hostId,
    length: t.length,
    width: t.width,
    depth: t.depth
  };
}
/** 🕳️ Append a rectangular through cut as a native reversible IFC diff. */
export async function insertIfc4x3RectangularSlabCut(snapshot: IfcSnapshot, input: SlabCutInsertion, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (typeof input?.hostId !== "bigint"
      || input.hostId < 1n
      || !input.position
      || [input.position.x, input.position.y, input.length, input.width].some(v => !Number.isFinite(v))
      || input.length <= 0
      || input.width <= 0
      || typeof input.openingGuid !== "string"
      || typeof input.relationGuid !== "string"
      || !guid.test(input.openingGuid)
      || !guid.test(input.relationGuid)
      || input.openingGuid === input.relationGuid) throw Error("slab-cut.input");
  const command = {
      ...input,
      position: {
        ...input.position
      }
    },
    t = await runIfcIoSteps(admit(snapshot, command.hostId, [command.openingGuid, command.relationGuid], captureIfcIoControl(source)), source, "slab-cut-admission");
  const {
      x,
      y
    } = command.position,
    {
      length: l,
      width: w
    } = command,
    margin = 16 * Number.EPSILON * Math.max(1, Math.abs(x), Math.abs(y), t.length, t.width, l, w);
  if (!(x - l / 2 > -t.length / 2 + margin && x + l / 2 < t.length / 2 - margin && y - w / 2 > -t.width / 2 + margin && y + w / 2 < t.width / 2 - margin)) throw Error("slab-cut.outside");
  const sx = x / t.scale,
    sy = y / t.scale,
    sl = l / t.scale,
    sw = w / t.scale,
    depth = t.nativeDepth,
    pad = depth * 0.1,
    cutDepth = depth + 2 * pad;
  if ([sx, sy, sl, sw, depth, pad, cutDepth].some(v => !Number.isFinite(v))
      || x !== 0 && sx === 0
      || y !== 0 && sy === 0
      || sl <= 0
      || sw <= 0
      || pad <= 0
      || cutDepth <= depth
      || -pad + cutDepth <= depth) throw Error("slab-cut.dimension");
  const nativeMargin = 16 * Number.EPSILON * Math.max(1, Math.abs(sx), Math.abs(sy), t.nativeLength, t.nativeWidth, sl, sw);
  if (!(sx - sl / 2 > -t.nativeLength / 2 + nativeMargin && sx + sl / 2 < t.nativeLength / 2 - nativeMargin && sy - sw / 2 > -t.nativeWidth / 2 + nativeMargin && sy + sw / 2 < t.nativeWidth / 2 - nativeMargin)) throw Error("slab-cut.outside");
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];
  let next = t.next;
  const add = (name: string, fields: Record<string, IfcValue>) => {
    const declarations = ifcAttributeDeclarations(name);
    if (!declarations) throw Error("slab-cut.declaration");
    const args = declarations.map(a => {
      const v = fields[a.name];
      if (v !== undefined) return v;
      if (a.derived) return {
        kind: "derived"
      } as IfcValue;
      if (a.optional) return {
        kind: "unset"
      } as IfcValue;
      throw Error("slab-cut.required");
    });
    for (const key of Object.keys(fields)) if (!declarations.some(a => a.name === key)) throw Error("slab-cut.field");
    const id = next++;
    added.push({
      index: snapshot.entities.length + added.length,
      entity: {
        id,
        name,
        args,
        complex: []
      }
    });
    return ref(id);
  };
  const p = add("IFCCARTESIANPOINT", {
      Coordinates: agg([ifcReal(sx), ifcReal(sy), ifcReal(-pad)])
    }),
    a = add("IFCAXIS2PLACEMENT3D", {
      Location: p
    }),
    placement = add("IFCLOCALPLACEMENT", {
      PlacementRelTo: ref(t.placement),
      RelativePlacement: a
    }),
    p2 = add("IFCCARTESIANPOINT", {
      Coordinates: agg([ifcReal(0), ifcReal(0)])
    }),
    a2 = add("IFCAXIS2PLACEMENT2D", {
      Location: p2
    }),
    profile = add("IFCRECTANGLEPROFILEDEF", {
      ProfileType: enumValue("AREA"),
      Position: a2,
      XDim: ifcReal(sl),
      YDim: ifcReal(sw)
    }),
    direction = add("IFCDIRECTION", {
      DirectionRatios: agg([ifcReal(0), ifcReal(0), ifcReal(1)])
    }),
    solid = add("IFCEXTRUDEDAREASOLID", {
      SweptArea: profile,
      ExtrudedDirection: direction,
      Depth: ifcReal(cutDepth)
    }),
    body = add("IFCSHAPEREPRESENTATION", {
      ContextOfItems: ref(t.context),
      RepresentationIdentifier: str("Body"),
      RepresentationType: str("SweptSolid"),
      Items: agg([solid])
    }),
    shape = add("IFCPRODUCTDEFINITIONSHAPE", {
      Representations: agg([body])
    }),
    opening = add("IFCOPENINGELEMENT", {
      GlobalId: str(command.openingGuid),
      ObjectPlacement: placement,
      Representation: shape,
      PredefinedType: enumValue("OPENING")
    });
  add("IFCRELVOIDSELEMENT", {
    GlobalId: str(command.relationGuid),
    RelatingBuildingElement: ref(command.hostId),
    RelatedOpeningElement: opening
  });
  return {
    entities: {
      added
    }
  };
}
