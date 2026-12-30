/** 🏗️ Extend the existing prism writer with an X-directed rectangular beam. */
export function applyBeamAuthoring(source: string): string {
  const replace = (before: string, after: string) => {
    if (source.split(before).length !== 2) throw Error(`beam.authoring-seam: ${before}`);
    source = source.replace(before, after);
  };
  replace('export type Ifc4x3PrismKind = "wall" | "slab" | "column";', 'export type Ifc4x3PrismKind = "wall" | "slab" | "column" | "beam";');
  replace('value.kind !== "slab" && value.kind !== "column")', 'value.kind !== "slab" && value.kind !== "column" && value.kind !== "beam")');
  replace('function verticalDirection(add: AddEntity): IfcValue {', `function positionedBeamAxis(add: AddEntity, value: WallDimensions, position: WallPosition): IfcValue {
  const start = position.x - value.length / 2, end = position.x + value.length / 2, centreZ = value.height / 2;
  const left = position.y - value.thickness / 2, right = position.y + value.thickness / 2;
  if (![start, end, centreZ, left, right].every(Number.isFinite) || !(start < position.x && end > position.x && left < position.y && right > position.y && centreZ > 0 && start + value.length > start)) throw Error("wall.input");
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(start), ifcReal(position.y), ifcReal(centreZ)]) });
  const axis = add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(1), ifcReal(0), ifcReal(0)]) });
  const refDirection = add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(0), ifcReal(1), ifcReal(0)]) });
  return add("IFCAXIS2PLACEMENT3D", { Location: point, Axis: axis, RefDirection: refDirection });
}
function verticalDirection(add: AddEntity): IfcValue {`);
  replace('XDim: ifcReal(value.length), YDim: ifcReal(value.thickness)', 'XDim: ifcReal(value.kind === "beam" ? value.thickness : value.length), YDim: ifcReal(value.kind === "beam" ? value.height : value.thickness)');
  replace('Depth: ifcReal(value.height) });\n  const representation', 'Depth: ifcReal(value.kind === "beam" ? value.length : value.height) });\n  const representation');
  replace('value.kind === "column" ? "IFCCOLUMN" : "IFCWALL"', 'value.kind === "column" ? "IFCCOLUMN" : value.kind === "beam" ? "IFCBEAM" : "IFCWALL"');
  replace('const wallAxis = position.x === 0 && position.y === 0 ? axis : positionedAxis(add, position);', 'const wallAxis = input.kind === "beam" ? positionedBeamAxis(add, input, position) : position.x === 0 && position.y === 0 ? axis : positionedAxis(add, position);');
  replace('export function* insertIfc4x3WallSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {', `export function insertIfc4x3WallSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {
  if (input && Object.getOwnPropertyDescriptor(input, "kind")?.value === "beam") {
    try {
      const keys = ["name", "length", "thickness", "height", "position", "guid", "kind", ...(Object.hasOwn(input, "containmentGuid") ? ["containmentGuid"] : []), ...(Object.hasOwn(input, "storeyId") ? ["storeyId"] : [])];
      if (!plain(input, keys)) throw Error("wall.input");
      checkDimensions(input, input.position);
      return insertIfc4x3WallCapturedSteps(snapshot, { ...input, position: { ...input.position } });
    } catch (error) { return beamInputFailure(error); }
  }
  return insertIfc4x3WallCapturedSteps(snapshot, input);
}
function* beamInputFailure(error: unknown): IfcIoSteps<IfcDiff> { throw error; }
function* insertIfc4x3WallCapturedSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {`);
  replace('  const axis = positionedAxis(add, wallInput.position);', '  const axis = wallInput.kind === "beam" ? positionedBeamAxis(add, wallInput, wallInput.position) : positionedAxis(add, wallInput.position);');
  return source;
}
