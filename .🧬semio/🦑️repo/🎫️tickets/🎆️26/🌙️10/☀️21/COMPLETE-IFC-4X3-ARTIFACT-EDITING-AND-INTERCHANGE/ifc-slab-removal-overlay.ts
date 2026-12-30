/** ✂️ Extend the R106 multi-cut source with bounded, ownership-checked removal. */
export function applySlabRemoval(source: string): string {
  const replace = (anchor: string, value: string) => {
    if (source.split(anchor).length !== 2) throw Error(`slab-removal seam changed: ${anchor}`);
    source = source.replace(anchor, value);
  };
  replace("function* admit(snapshot: IfcSnapshot, hostId: bigint, guids: readonly string[], control: IfcIoControl):", "function* admit(snapshot: IfcSnapshot, hostId: bigint, guids: readonly string[], control: IfcIoControl, removalId?: bigint):");
  replace("existingCuts: { x:number; y:number; length:number; width:number }[];", "existingCuts: { x:number; y:number; length:number; width:number; openingId: bigint; ownedIds: bigint[] }[];");
  replace("    width: number;\n  }[] = [];", "    width: number;\n    openingId: bigint;\n    ownedIds: bigint[];\n  }[] = [];");
  replace("      width: cutWidth\n    });", "      width: cutWidth,\n      openingId: opening.id,\n      ownedIds: [relation.id, opening.id, cutPlacement.id, cutAxis.id, point.id, cutShape.id, cutBody.id, cutSolid.id, cutProfile.id, profileAxis.id, profilePoint.id, direction.id]\n    });");
  replace("    for (const [child, owner] of ownedChain) owned(child, owner);", `    const authoredFields: Record<string, string[]> = {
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
    for (const row of removalId === opening.id ? [relation, ...ownedChain.map(([child]) => child)] : []) {
      yield;
      const declarations = ifcAttributeDeclarations(row.name), allowed = authoredFields[row.name];
      if (!declarations || !allowed || declarations.some((declaration, index) => !allowed.includes(declaration.name.toUpperCase()) && row.args[index]?.kind !== "unset")) throw Error("slab-removal.foreign");
    }
    for (const [child, owner] of ownedChain) owned(child, owner);`);
  source += `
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
`;
  return source;
}
