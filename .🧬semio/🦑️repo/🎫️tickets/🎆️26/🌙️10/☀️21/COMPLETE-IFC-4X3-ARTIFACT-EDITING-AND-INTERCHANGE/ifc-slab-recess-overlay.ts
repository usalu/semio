/** 🕳️ Add an isolated blind-recess operation to the admitted slab source. */
export function applySlabRecess(source: string): string {
  const metadataSeam = "removalId === opening.id ?";
  if (source.split(metadataSeam).length !== 2) throw Error("slab-recess.metadata-seam");
  const admissionSeam = "control: IfcIoControl, removalId?: bigint):";
  if (source.split(admissionSeam).length !== 2) throw Error("slab-recess.admission-seam");
  source = source.replace(admissionSeam, "control: IfcIoControl, removalId?: bigint, requireOwnedVoidFields = false):");
  source = source.replace(metadataSeam, "(removalId === opening.id || requireOwnedVoidFields) ?");
  const start = source.indexOf("export async function insertIfc4x3RectangularSlabCut(");
  const end = source.indexOf("\n}\n", start);
  if (start < 0 || end < 0) throw Error("slab-recess.seam");
  let operation = source.slice(start, end + 2);
  const replace = (before: string, after: string) => {
    if (operation.split(before).length !== 2) throw Error(`slab-recess.seam: ${before}`);
    operation = operation.replace(before, after);
  };
  replace("insertIfc4x3RectangularSlabCut(snapshot: IfcSnapshot, input: SlabCutInsertion", "insertIfc4x3RectangularSlabRecess(snapshot: IfcSnapshot, input: SlabCutInsertion & { depth: number }");
  replace('  if (typeof input?.hostId !== "bigint"', '  if (!Number.isFinite(input?.depth) || input.depth <= 0 || typeof input?.hostId !== "bigint"');
  replace("[command.openingGuid, command.relationGuid], captureIfcIoControl(source))", "[command.openingGuid, command.relationGuid], captureIfcIoControl(source), undefined, true)");
  replace("  const sx = x / t.scale,", `  const remaining = t.depth - command.depth;
  const verticalMargin = 16 * Number.EPSILON * Math.max(1, t.depth, command.depth);
  if (!(remaining > verticalMargin)) throw Error("slab-recess.depth");
  const sx = x / t.scale,`);
  replace("    cutDepth = depth + 2 * pad;", "    cutDepth = command.depth / t.scale + pad,\n    bottom = depth - command.depth / t.scale;");
  replace("[sx, sy, sl, sw, depth, pad, cutDepth]", "[sx, sy, sl, sw, depth, pad, cutDepth, bottom]");
  replace("      || cutDepth <= depth\n      || -pad + cutDepth <= depth", "      || !(bottom > 16 * Number.EPSILON * Math.max(1, depth))\n      || !(bottom < depth)\n      || !(bottom + cutDepth > depth)");
  replace("ifcReal(-pad)", "ifcReal(bottom)");
  replace('PredefinedType: enumValue("OPENING")', 'PredefinedType: enumValue("RECESS")');
  return source + "\n" + operation + "\n";
}
