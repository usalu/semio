import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import { ifcNumber, ifcReal } from "../🚪️io/step.ts";
import { captureIfcIoControl, runIfcIoSteps, type IfcIoControl, type IfcIoSteps } from "../🚪️io/control.ts";
import { IfcGeometryGraph } from "../🚪️io/geometry.ts";
import { declaredField, entityValues } from "./model-fields.ts";
import { LengthUnitWork } from "../../../../../📐️geometry/📏️units/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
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
  existingCuts: { x:number; y:number; length:number; width:number; openingId: bigint; ownedIds: bigint[] }[];
};
function* admit(snapshot: IfcSnapshot, hostId: bigint, guids: readonly string[], control: IfcIoControl, removalId?: bigint, requireOwnedVoidFields = false): IfcIoSteps<Admitted> {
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
  const hostVoids: IfcEntity[] = [];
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
    if (host === hostId) hostVoids.push(row);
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
  const existingCuts: {
    x: number;
    y: number;
    length: number;
    width: number;
    openingId: bigint;
    ownedIds: bigint[];
  }[] = [];
  const owned = (child: IfcEntity, owner: IfcEntity) => {
    if (expected.has(child.id)) throw Error("slab-cut.shared");
    expected.set(child.id, owner.id);
  };
  for (const relation of hostVoids) {
    yield;
    if (existingCuts.length >= 255) throw Error("slab-cut.limit");
    const opening = get(idOf(field(relation, "RelatedOpeningElement")), "IFCOPENINGELEMENT");
    const kind = field(opening, "PredefinedType");
    if (kind?.kind !== "enum" || (kind.value !== "OPENING" && kind.value !== "RECESS")) throw Error("slab-cut.void");
    const cutPlacement = get(idOf(field(opening, "ObjectPlacement")), "IFCLOCALPLACEMENT");
    if (idOf(field(cutPlacement, "PlacementRelTo")) !== placement.id) throw Error("slab-cut.placement");
    const cutAxis = get(idOf(field(cutPlacement, "RelativePlacement")), "IFCAXIS2PLACEMENT3D");
    if (field(cutAxis, "Axis")?.kind !== "unset"
      || field(cutAxis, "RefDirection")?.kind !== "unset") throw Error("slab-cut.alignment");
    const point = get(idOf(field(cutAxis, "Location")), "IFCCARTESIANPOINT"),
      coordinates = field(point, "Coordinates");
    if (coordinates?.kind !== "aggregate" || coordinates.value.length !== 3) throw Error("slab-cut.placement");
    const [x, y, z] = coordinates.value.map(value => ifcNumber(value));
    if (x === undefined
      || y === undefined
      || z === undefined
      || ![x, y, z].every(Number.isFinite)) throw Error("slab-cut.dimension");
    const cutShape = get(idOf(field(opening, "Representation")), "IFCPRODUCTDEFINITIONSHAPE"),
      cutReps = field(cutShape, "Representations");
    if (cutReps?.kind !== "aggregate" || cutReps.value.length !== 1) throw Error("slab-cut.shape");
    const cutBody = get(idOf(cutReps.value[0]), "IFCSHAPEREPRESENTATION"),
      cutItems = field(cutBody, "Items"),
      cutIdentifier = field(cutBody, "RepresentationIdentifier"),
      cutBodyType = field(cutBody, "RepresentationType");
    if (idOf(field(cutBody, "ContextOfItems")) !== context.id
      || cutIdentifier?.kind !== "string"
      || cutIdentifier.value !== "Body"
      || cutBodyType?.kind !== "string"
      || cutBodyType.value !== "SweptSolid"
      || cutItems?.kind !== "aggregate"
      || cutItems.value.length !== 1) throw Error("slab-cut.body");
    const cutSolid = get(idOf(cutItems.value[0]), "IFCEXTRUDEDAREASOLID"),
      cutProfile = get(idOf(field(cutSolid, "SweptArea")), "IFCRECTANGLEPROFILEDEF"),
      profileKind = field(cutProfile, "ProfileType");
    if (profileKind?.kind !== "enum"
      || profileKind.value !== "AREA"
      || !identity(field(cutProfile, "Position"), 2)
      || field(cutSolid, "Position")?.kind !== "unset"
      || !vector(field(cutSolid, "ExtrudedDirection"), "IFCDIRECTION", "DirectionRatios", [0, 0, 1])) throw Error("slab-cut.alignment");
    const profileAxis = get(idOf(field(cutProfile, "Position")), "IFCAXIS2PLACEMENT2D"),
      profilePoint = get(idOf(field(profileAxis, "Location")), "IFCCARTESIANPOINT"),
      direction = get(idOf(field(cutSolid, "ExtrudedDirection")), "IFCDIRECTION");
    if (field(profileAxis, "RefDirection")?.kind !== "unset") throw Error("slab-cut.alignment");
    const cutLength = ifcNumber(field(cutProfile, "XDim")),
      cutWidth = ifcNumber(field(cutProfile, "YDim")),
      cutDepth = ifcNumber(field(cutSolid, "Depth"));
    if (![cutLength, cutWidth, cutDepth, z + cutDepth].every(Number.isFinite)
      || cutLength <= 0
      || cutWidth <= 0
      || cutDepth <= 0
      || !(kind.value === "OPENING" ? z < 0 && z + cutDepth > d :
        z > 16 * Number.EPSILON * Math.max(1, d) && z < d - 16 * Number.EPSILON * Math.max(1, d) && z + cutDepth > d)) throw Error("slab-cut.dimension");
    const margin = 16 * Number.EPSILON * Math.max(1, Math.abs(x), Math.abs(y), l, w, cutLength, cutWidth);
    if (!(x - cutLength / 2 > -l / 2 + margin
      && x + cutLength / 2 < l / 2 - margin
      && y - cutWidth / 2 > -w / 2 + margin
      && y + cutWidth / 2 < w / 2 - margin)) throw Error("slab-cut.outside");
    for (const prior of existingCuts) {
      yield;
      const separation = 16 * Number.EPSILON * Math.max(1, Math.abs(x), Math.abs(y), Math.abs(prior.x), Math.abs(prior.y), cutLength, cutWidth, prior.length, prior.width);
      if (!(x + cutLength / 2 + separation < prior.x - prior.length / 2
      || prior.x + prior.length / 2 + separation < x - cutLength / 2
      || y + cutWidth / 2 + separation < prior.y - prior.width / 2
      || prior.y + prior.width / 2 + separation < y - cutWidth / 2)) throw Error("slab-cut.overlap");
    }
    existingCuts.push({
      x,
      y,
      length: cutLength,
      width: cutWidth,
      openingId: opening.id,
      ownedIds: [relation.id, opening.id, cutPlacement.id, cutAxis.id, point.id, cutShape.id, cutBody.id, cutSolid.id, cutProfile.id, profileAxis.id, profilePoint.id, direction.id]
    });
    const ownedChain: [IfcEntity, IfcEntity][] = [
      [opening, relation], [cutPlacement, opening], [cutAxis, cutPlacement], [point, cutAxis],
      [cutShape, opening], [cutBody, cutShape], [cutSolid, cutBody], [cutProfile, cutSolid],
      [profileAxis, cutProfile], [profilePoint, profileAxis], [direction, cutSolid]
    ];
    const authoredFields: Record<string, string[]> = {
      IFCRELVOIDSELEMENT: ["GLOBALID", "RELATINGBUILDINGELEMENT", "RELATEDOPENINGELEMENT"],
      IFCOPENINGELEMENT: ["GLOBALID", "OBJECTPLACEMENT", "REPRESENTATION", "PREDEFINEDTYPE"],
      IFCLOCALPLACEMENT: ["PLACEMENTRELTO", "RELATIVEPLACEMENT"],
      IFCAXIS2PLACEMENT3D: ["LOCATION"], IFCCARTESIANPOINT: ["COORDINATES"],
      IFCPRODUCTDEFINITIONSHAPE: ["REPRESENTATIONS"],
      IFCSHAPEREPRESENTATION: ["CONTEXTOFITEMS", "REPRESENTATIONIDENTIFIER", "REPRESENTATIONTYPE", "ITEMS"],
      IFCEXTRUDEDAREASOLID: ["SWEPTAREA", "EXTRUDEDDIRECTION", "DEPTH"],
      IFCRECTANGLEPROFILEDEF: ["PROFILETYPE", "POSITION", "XDIM", "YDIM"],
      IFCAXIS2PLACEMENT2D: ["LOCATION"], IFCDIRECTION: ["DIRECTIONRATIOS"]
    };
    for (const row of (removalId === opening.id || requireOwnedVoidFields) ? [relation, ...ownedChain.map(([child]) => child)] : []) {
      yield;
      const declarations = ifcAttributeDeclarations(row.name), allowed = authoredFields[row.name];
      if (!declarations || !allowed || declarations.some((declaration, index) => !allowed.includes(declaration.name.toUpperCase()) && row.args[index]?.kind !== "unset")) throw Error("slab-removal.foreign");
    }
    for (const [child, owner] of ownedChain) owned(child, owner);
  }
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
    nativeDepth: d,
    existingCuts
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
  for (const cut of t.existingCuts) {
    const gap = 16 * Number.EPSILON * Math.max(1, Math.abs(sx), Math.abs(sy), Math.abs(cut.x), Math.abs(cut.y), sl, sw, cut.length, cut.width);
    if (!(sx + sl/2 + gap < cut.x - cut.length/2
      || cut.x + cut.length/2 + gap < sx - sl/2
      || sy + sw/2 + gap < cut.y - cut.width/2
      || cut.y + cut.width/2 + gap < sy - sw/2)) throw Error("slab-cut.overlap");
  }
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

/** ✂️ Remove one admitted rectangular slab opening and its exclusive native rows. */
export async function removeIfc4x3RectangularSlabCut(snapshot: IfcSnapshot, input: { hostId: bigint; openingId: bigint }, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (typeof input?.hostId !== "bigint" || input.hostId < 1n || typeof input.openingId !== "bigint" || input.openingId < 1n || input.hostId === input.openingId) throw Error("slab-removal.input");
  const { hostId, openingId } = input;
  const control = captureIfcIoControl(source);
  const admitted = await runIfcIoSteps(admit(snapshot, hostId, [], control, openingId), source, "slab-removal-admission");
  const target = admitted.existingCuts.find(cut => cut.openingId === openingId);
  if (!target) throw Error("slab-removal.target");
  return await runIfcIoSteps(removalSteps(snapshot, target.ownedIds, control), source, "slab-removal-references");
}
function* removalSteps(snapshot: IfcSnapshot, ownedIds: bigint[], control: IfcIoControl): IfcIoSteps<IfcDiff> {
  const owned = new Set(ownedIds), removed: { id: bigint; index: number }[] = [];
  let values = 0;
  for (const args of [snapshot.header.fileDescription, snapshot.header.fileName, snapshot.header.fileSchema]) {
    for (const value of entityValues({ id: 0n, name: "", args, complex: [] })) {
      yield;
      if (++values > control.maxValues!) throw Error("slab-removal.value-limit");
      if (value.kind === "reference" && owned.has(value.value)) throw Error("slab-removal.inbound");
    }
  }
  for (const [index, row] of snapshot.entities.entries()) {
    yield;
    if (owned.has(row.id)) { removed.push({ id: row.id, index }); continue; }
    for (const value of entityValues(row)) {
      yield;
      if (++values > control.maxValues!) throw Error("slab-removal.value-limit");
      if (value.kind === "reference" && owned.has(value.value)) throw Error("slab-removal.inbound");
    }
  }
  if (removed.length !== owned.size || owned.size !== 12) throw Error("slab-removal.ownership");
  return { entities: { removed } };
}

export async function insertIfc4x3RectangularSlabRecess(snapshot: IfcSnapshot, input: SlabCutInsertion & { depth: number }, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (!Number.isFinite(input?.depth) || input.depth <= 0 || typeof input?.hostId !== "bigint"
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
    t = await runIfcIoSteps(admit(snapshot, command.hostId, [command.openingGuid, command.relationGuid], captureIfcIoControl(source), undefined, true), source, "slab-cut-admission");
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
  const remaining = t.depth - command.depth;
  const verticalMargin = 16 * Number.EPSILON * Math.max(1, t.depth, command.depth);
  if (!(remaining > verticalMargin)) throw Error("slab-recess.depth");
  const sx = x / t.scale,
    sy = y / t.scale,
    sl = l / t.scale,
    sw = w / t.scale,
    depth = t.nativeDepth,
    pad = depth * 0.1,
    cutDepth = command.depth / t.scale + pad,
    bottom = depth - command.depth / t.scale;
  if ([sx, sy, sl, sw, depth, pad, cutDepth, bottom].some(v => !Number.isFinite(v))
      || x !== 0 && sx === 0
      || y !== 0 && sy === 0
      || sl <= 0
      || sw <= 0
      || pad <= 0
      || !(bottom > 16 * Number.EPSILON * Math.max(1, depth))
      || !(bottom < depth)
      || !(bottom + cutDepth > depth)) throw Error("slab-cut.dimension");
  const nativeMargin = 16 * Number.EPSILON * Math.max(1, Math.abs(sx), Math.abs(sy), t.nativeLength, t.nativeWidth, sl, sw);
  if (!(sx - sl / 2 > -t.nativeLength / 2 + nativeMargin && sx + sl / 2 < t.nativeLength / 2 - nativeMargin && sy - sw / 2 > -t.nativeWidth / 2 + nativeMargin && sy + sw / 2 < t.nativeWidth / 2 - nativeMargin)) throw Error("slab-cut.outside");
  for (const cut of t.existingCuts) {
    const gap = 16 * Number.EPSILON * Math.max(1, Math.abs(sx), Math.abs(sy), Math.abs(cut.x), Math.abs(cut.y), sl, sw, cut.length, cut.width);
    if (!(sx + sl/2 + gap < cut.x - cut.length/2
      || cut.x + cut.length/2 + gap < sx - sl/2
      || sy + sw/2 + gap < cut.y - cut.width/2
      || cut.y + cut.width/2 + gap < sy - sw/2)) throw Error("slab-cut.overlap");
  }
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
      Coordinates: agg([ifcReal(sx), ifcReal(sy), ifcReal(bottom)])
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
      PredefinedType: enumValue("RECESS")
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
