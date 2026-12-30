/** 🪟 Ticket-only source overlay for an unfilled hosted opening deletion. */
const base = process.cwd() + "/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const { IfcGeometryGraph } = await import(base + "/🚪️io/geometry.ts");
const { captureIfcIoControl, ifcCheckpoint } = await import(base + "/🚪️io/control.ts");
const { ifcAttributeDeclarations } = await import(base + "/🧬️schema/📚️catalog/🟦️.ts");
const { declaredField, entityValues } = await import(base + "/🧪️prototype/model-fields.ts");
type IfcSnapshot = Parameters<typeof IfcGeometryGraph.capture>[0];
type IfcIoControl = Parameters<typeof captureIfcIoControl>[0];
type IfcEntity = IfcSnapshot["entities"][number];

function* headerValues(snapshot: IfcSnapshot) {
  for (const args of [snapshot.header.fileDescription, snapshot.header.fileName, snapshot.header.fileSchema]) {
    yield* entityValues({ id: 0n, name: "", args, complex: [] });
  }
}

/** ✂️ Remove one unfilled opening and its sole authenticated wall void relation. */
export async function removeWallOpeningDiff(snapshot: IfcSnapshot, openingId: bigint, source: IfcIoControl = {}, expectedHost?: bigint) {
  if (typeof openingId !== "bigint" || openingId < 1n ||
      (expectedHost !== undefined && (typeof expectedHost !== "bigint" || expectedHost < 1n || expectedHost === openingId))) {
    throw Error("opening-remove.input");
  }
  const control = captureIfcIoControl(source);
  const graph = (await IfcGeometryGraph.capture(snapshot, control)).artifact;
  if (!graph) throw Error("opening-remove.graph");
  const opening = graph.indexed(openingId);
  const valid = (row: IfcEntity | undefined, name: string) => {
    const attributes = ifcAttributeDeclarations(name);
    return !!row && row.name === name && !row.complex?.length && !!attributes && row.args.length === attributes.length;
  };
  if (!opening || !valid(opening.entity, "IFCOPENINGELEMENT")) throw Error("opening-remove.target");

  let scanned = 0;
  let relation: { id: bigint; index: number } | undefined;
  let hostId: bigint | undefined;
  const ids = new Set<bigint>();
  for (const [index, row] of graph.snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "opening-remove-relations", index, graph.snapshot.entities.length);
    if (ids.has(row.id)) throw Error("opening-remove.duplicate");
    ids.add(row.id);
    if (row.name !== "IFCRELVOIDSELEMENT") continue;
    let references = 0;
    for (const value of entityValues(row)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-values", scanned, 0);
      if (value.kind === "reference" && value.value === openingId) references++;
    }
    if (!references) continue;
    const related = declaredField(row, "RELATEDOPENINGELEMENT").value;
    const relating = declaredField(row, "RELATINGBUILDINGELEMENT").value;
    if (relation || !valid(row, "IFCRELVOIDSELEMENT") || references !== 1 ||
        related?.kind !== "reference" || related.value !== openingId || relating?.kind !== "reference" ||
        (expectedHost !== undefined && relating.value !== expectedHost)) throw Error("opening-remove.relation");
    relation = { id: row.id, index };
    hostId = relating.value;
  }
  if (!relation || hostId === undefined || !valid(graph.lookup(hostId), "IFCWALL")) throw Error("opening-remove.relation");

  const removedIds = new Set([openingId, relation.id]);
  for (const value of headerValues(graph.snapshot)) {
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-header", scanned, 0);
    if (value.kind === "reference" && removedIds.has(value.value)) throw Error("opening-remove.inbound");
  }
  for (const [index, row] of graph.snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "opening-remove-references", index, graph.snapshot.entities.length);
    if (row.id === relation.id) continue;
    for (const value of entityValues(row)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "opening-remove-values", scanned, 0);
      if (value.kind === "reference" && removedIds.has(value.value)) throw Error("opening-remove.inbound");
    }
  }
  await ifcCheckpoint(control, "opening-remove-complete", scanned, scanned);
  const removed = [{ id: openingId, index: opening.ordinal }, relation].sort((a, b) => a.index - b.index);
  return { diff: { entities: { removed } }, hostId };
}
