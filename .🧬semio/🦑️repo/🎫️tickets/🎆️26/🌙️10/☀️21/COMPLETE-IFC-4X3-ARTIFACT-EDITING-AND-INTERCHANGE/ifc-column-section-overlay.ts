/** 🧱 Admits private, upright column sections. */
function replace(source: string, before: string, after: string): string {
  if (source.split(before).length !== 2) throw Error("column.section-seam: " + before);
  return source.replace(before, after);
}
export function applyColumnSection(source: string): string {
  source = replace(source, '  const depth = dimension(item, "DEPTH");', `  const vector = (value: IfcValue | undefined) => {
    const direction = byId.get(oneReference(value) ?? 0n);
    if (!direction || direction.name !== "IFCDIRECTION" || direction.complex?.length) return;
    const ratios = declaredField(direction, "DIRECTIONRATIOS").value;
    if (ratios?.kind !== "aggregate" || ratios.value.length !== 3) return;
    const values = ratios.value.map(v => v.kind === "real" || v.kind === "integer" ? ifcNumber(v) : NaN);
    return values.every(Number.isFinite) ? values : undefined;
  };
  const uprightAxis = (axis: IfcEntity | undefined) => {
    if (axis?.name !== "IFCAXIS2PLACEMENT3D" || axis.complex?.length) return false;
    const point = byId.get(oneReference(declaredField(axis, "LOCATION").value) ?? 0n);
    if (point?.name !== "IFCCARTESIANPOINT" || point.complex?.length) return false;
    const coords = declaredField(point, "COORDINATES").value;
    if (coords?.kind !== "aggregate" || coords.value.length !== 3 || !coords.value.every(v => (v.kind === "real" || v.kind === "integer") && Number.isFinite(ifcNumber(v)) && Math.abs(ifcNumber(v)) <= 1e100)) return false;
    const z = declaredField(axis, "AXIS").value, x = declaredField(axis, "REFDIRECTION").value;
    const zv = z?.kind === "unset" ? [0, 0, 1] : vector(z), xv = x?.kind === "unset" ? [1, 0, 0] : vector(x);
    return !!zv && !!xv && zv[0] === 0 && zv[1] === 0 && zv[2] === 1 && xv[2] === 0 && ((Math.abs(xv[0]!) === 1 && xv[1] === 0) || (Math.abs(xv[1]!) === 1 && xv[0] === 0));
  };
  const direction = vector(declaredField(item, "EXTRUDEDDIRECTION").value);
  let columnSafe = product.name === "IFCCOLUMN" && !!direction && direction[0] === 0 && direction[1] === 0 && direction[2] === 1 && declaredField(item, "POSITION").value?.kind === "unset";
  const context = byId.get(oneReference(declaredField(representation, "CONTEXTOFITEMS").value) ?? 0n);
  const contextDimension = context && declaredField(context, "COORDINATESPACEDIMENSION").value;
  if (context?.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT" || context.complex?.length || contextDimension?.kind !== "integer" || contextDimension.value !== 3n || !uprightAxis(byId.get(oneReference(declaredField(context, "WORLDCOORDINATESYSTEM").value) ?? 0n))) columnSafe = false;
  let placement = oneReference(declaredField(product, "OBJECTPLACEMENT").value);
  const visited = new Set<bigint>();
  while (columnSafe && placement !== undefined) {
    if (visited.has(placement) || visited.size >= 128) { columnSafe = false; break; }
    visited.add(placement);
    const local = byId.get(placement);
    if (local?.name !== "IFCLOCALPLACEMENT" || local.complex?.length || !uprightAxis(byId.get(oneReference(declaredField(local, "RELATIVEPLACEMENT").value) ?? 0n))) { columnSafe = false; break; }
    const parent = declaredField(local, "PLACEMENTRELTO").value;
    if (parent?.kind !== "unset" && parent?.kind !== "reference") { columnSafe = false; break; }
    placement = oneReference(parent);
  }
  if (!visited.size) columnSafe = false;
  const depth = dimension(item, "DEPTH");`);
  source = replace(source, '  const profile = product.name === "IFCBEAM" ?', '  const profile = (product.name === "IFCBEAM" || columnSafe) ?');
  source = replace(source, '  let scanned = 0;', '  let scanned = 0;\n  const productReferences = new Map<bigint, number>();');
  source = replace(source, "      if (value.value === rectangle?.id) {", "      if (columnSafe && product.name === \"IFCCOLUMN\" && value.value === productId) {\n        const related = record.name === \"IFCRELCONTAINEDINSPATIALSTRUCTURE\" && !record.complex?.length ? declaredField(record, \"RELATEDELEMENTS\").value : undefined;\n        let matches = 0;\n        if (related?.kind === \"aggregate\") for (const v of related.value) {\n          if (++scanned % 1024 === 0) await ifcCheckpoint(control, \"extrusion-references\", scanned, 0);\n          if (v === value) { matches = 1; break; }\n        }\n        const references = (productReferences.get(record.id) ?? 0) + 1;\n        productReferences.set(record.id, references);\n        if (matches !== 1 || references !== 1) columnSafe = false;\n      }\n      if (value.value === rectangle?.id) {");
  source = replace(source, '        if (value.kind === "reference" && value.value === rectangle.id) sharedProfile = true;', '        if (value.kind === "reference" && value.value === rectangle.id) sharedProfile = true;\n        if (value.kind === "reference" && value.value === productId) columnSafe = false;');
  source = replace(source, '  const section = rectangle && width && height && ownedProfile === 1 && !sharedProfile', '  const section = rectangle && (product.name !== "IFCCOLUMN" || columnSafe) && width && height && ownedProfile === 1 && !sharedProfile');
  return source;
}
export function applyColumnSectionUi(source: string): string {
  source = replace(source, '    const beam = selected?.typeName === "IFCBEAM";', '    const beam = selected?.typeName === "IFCBEAM", column = selected?.typeName === "IFCCOLUMN" && !!extrusion?.section;\n    element("beam-section-width-label").textContent = column ? (locale === "de" ? "Breite (Modelleinheiten)" : "Width (model units)") : text.beamProfileWidth;\n    element("beam-section-height-label").textContent = column ? (locale === "de" ? "Tiefe (Modelleinheiten)" : "Depth (model units)") : text.beamProfileHeight;');
  source = replace(source, 'element("extrusion-label").textContent = beam ? text.beamLength : text.extrusionDepth;', 'element("extrusion-label").textContent = column ? (locale === "de" ? "Höhe (Modelleinheiten)" : "Height (model units)") : beam ? text.beamLength : text.extrusionDepth;');
  source = replace(source, 'beam && extrusion && !extrusion.section ? text.beamSectionUnavailable : "";', '(beam || selected?.typeName === "IFCCOLUMN") && extrusion && !extrusion.section ? text.beamSectionUnavailable : "";');
  return source;
}
