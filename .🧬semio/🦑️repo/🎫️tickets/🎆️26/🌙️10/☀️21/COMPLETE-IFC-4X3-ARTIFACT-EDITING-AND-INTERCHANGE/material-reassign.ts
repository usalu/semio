const base = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { IfcGeometryGraph } = await import(`${base}/🚪️io/geometry.ts`);
const { captureIfcIoControl, ifcCheckpoint } = await import(`${base}/🚪️io/control.ts`);
const { ifcAttributeDeclarations, ifcIsSubtype } = await import(`${base}/🧬️schema/📚️catalog/🟦️.ts`);
const { declaredField } = await import(`${base}/🧪️prototype/model-fields.ts`);
const { inspectMaterials } = await import(`${base}/🧪️prototype/material-inspector.ts`);

/** 🔁 Replace an exclusively owned occurrence material without changing the relation identity. */
export async function reassignMaterialDiff(snapshot: any, supplied: { product: bigint; relation: bigint; expectedMaterial: bigint; material: { kind: "existing"; id: bigint } | { kind: "new"; name: string } }, source: any = {}) {
  if (!supplied || [supplied.product, supplied.relation, supplied.expectedMaterial].some(id => typeof id !== "bigint" || id < 1n) || !supplied.material) throw Error("material.input");
  const { product, relation, expectedMaterial } = supplied, material = { ...supplied.material };
  if (material.kind === "existing" ? typeof material.id !== "bigint" || material.id < 1n : material.kind !== "new" || typeof material.name !== "string" || !material.name.trim() || Array.from(material.name).length > 255) throw Error("material.input");
  const control = captureIfcIoControl(source), captured = await IfcGeometryGraph.capture(snapshot, control), graph = captured.artifact;
  if (!graph) throw Error("material.graph");
  const occurrence = graph.lookup(product), association = graph.lookup(relation), old = graph.lookup(expectedMaterial);
  if (!occurrence || occurrence.complex?.length || !ifcIsSubtype(occurrence.name, "IFCELEMENT") || ifcIsSubtype(occurrence.name, "IFCFEATUREELEMENT") || association?.name !== "IFCRELASSOCIATESMATERIAL" || association.complex?.length || old?.name !== "IFCMATERIAL" || old.complex?.length) throw Error("material.selection");
  const related = declaredField(association, "RELATEDOBJECTS").value, target = declaredField(association, "RELATINGMATERIAL");
  if (related?.kind !== "aggregate" || related.value.length !== 1 || related.value[0]?.kind !== "reference" || related.value[0].value !== product || target.value?.kind !== "reference" || target.value.value !== expectedMaterial) throw Error("material.stale-or-shared");
  const inspection = await inspectMaterials(graph.snapshot, product, control);
  if (inspection.diagnostics.length || inspection.assignments.length !== 1 || inspection.assignments[0].scope !== "occurrence" || inspection.assignments[0].relationId !== relation || inspection.assignments[0].material.id !== expectedMaterial) throw Error("material.ambiguous");
  let replacement: bigint, added: any[] = [];
  if (material.kind === "existing") {
    const entity = graph.lookup(material.id);
    if (!entity || entity.name !== "IFCMATERIAL" || entity.complex?.length || material.id === expectedMaterial) throw Error("material.selection");
    replacement = material.id;
  } else {
    let maximum = 0n;
    for (const [index, entity] of graph.snapshot.entities.entries()) { if (index % 512 === 0) await ifcCheckpoint(control, "material-reassign", index, graph.snapshot.entities.length); if (entity.id > maximum) maximum = entity.id; }
    if (maximum >= 18446744073709551615n) throw Error("material.ids");
    replacement = maximum + 1n;
    const declarations = ifcAttributeDeclarations("IFCMATERIAL");
    if (!declarations) throw Error("material.declaration");
    const args = declarations.map((attribute: any) => attribute.name.toUpperCase() === "NAME" ? { kind: "string", value: material.name } : { kind: "unset" });
    added = [{ index: graph.snapshot.entities.length, entity: { id: replacement, name: "IFCMATERIAL", args, complex: [] } }];
  }
  await ifcCheckpoint(control, "material-reassign-complete", 1, 1);
  return { entities: { ...(added.length ? { added } : {}), modified: [{ id: relation, diff: { args: { modified: [{ index: target.index, value: { kind: "reference", value: replacement } }] } } }] } };
}
