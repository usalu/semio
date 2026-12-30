/** 📐 Proposes independent rectangular section dimensions for a directly owned beam. */
export function applyBeamSectionEditing(source: string): string {
  const edits: readonly [string, string][] = [
    [
      'import { declaredField, entityValues } from "./model-fields.ts";',
      'import { declaredField, entityValues } from "./model-fields.ts";\nimport type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";',
    ],
    [
      'export type ExtrusionDepth = { product: bigint; item: bigint; index: number; domain: IfcTypeExpression; value: number };',
      'type Dimension = { index: number; domain: IfcTypeExpression; value: number };\n' +
      'export type BeamSection = { profile: bigint; width: Dimension; height: Dimension };\n' +
      'export type ExtrusionDepth = Dimension & { product: bigint; item: bigint; section?: BeamSection };',
    ],
    [
      '/** 📐 Prove the selected product owns a single direct extrusion before exposing its depth. */',
      `function dimension(entity: IfcEntity, name: string): Dimension | undefined {
  const { index, domain, value } = declaredField(entity, name);
  if (!domain || value?.kind !== "real") return;
  const number = ifcNumber(value);
  if (Number.isFinite(number) && number > 0) return { index, domain, value: number };
}

/** 📐 Prove the selected product owns a single direct extrusion before exposing its depth. */`,
    ],
    [
      '  const depth = declaredField(item, "DEPTH");\n  if (depth.value?.kind !== "real" || !depth.domain || ifcNumber(depth.value) <= 0) return undefined;',
      `  const depth = dimension(item, "DEPTH");
  if (!depth) return;
  const profile = product.name === "IFCBEAM" ? byId.get(oneReference(declaredField(item, "SWEPTAREA").value) ?? 0n) : undefined;
  const profileType = profile && declaredField(profile, "PROFILETYPE").value;
  const rectangle = profile?.name === "IFCRECTANGLEPROFILEDEF" && !profile.complex?.length &&
    profileType?.kind === "enum" && profileType.value === "AREA" ? profile : undefined;
  const width = rectangle && dimension(rectangle, "XDIM"), height = rectangle && dimension(rectangle, "YDIM");
  let ownedProfile = 0, sharedProfile = false;`,
    ],
    [
      '      const owner = owners.get(value.value);',
      `      if (value.value === rectangle?.id) {
        if (record.id === item.id) ownedProfile++;
        else sharedProfile = true;
      }
      const owner = owners.get(value.value);`,
    ],
    [
      '  return { product: productId, item: item.id, index: depth.index, domain: depth.domain, value: ifcNumber(depth.value) };',
      `  if (rectangle) {
    for (const args of [snapshot.header.fileDescription, snapshot.header.fileName, snapshot.header.fileSchema]) {
      for (const value of entityValues({ id: 0n, name: "", args, complex: [] })) {
        if (++scanned % 1024 === 0) await ifcCheckpoint(control, "extrusion-references", scanned, 0);
        if (value.kind === "reference" && value.value === rectangle.id) sharedProfile = true;
      }
    }
  }
  const section = rectangle && width && height && ownedProfile === 1 && !sharedProfile
    ? { profile: rectangle.id, width, height }
    : undefined;
  return { product: productId, item: item.id, ...depth, ...(section && { section }) };`,
    ],
  ];
  for (const [before, after] of edits) {
    if (source.split(before).length !== 2) throw Error("beam.section-seam: " + before);
    source = source.replace(before, () => after);
  }
  return source + `

/** 🧱 Stages a single reversible native change for independently owned beam dimensions. */
export function beamDimensionsDiff(target: ExtrusionDepth, length: IfcValue, width: IfcValue, height: IfcValue): IfcDiff {
  const section = target.section;
  if (!section) throw Error("beam.section-unavailable");
  const groups: { id: bigint; fields: [Dimension, IfcValue][] }[] = [
    { id: target.item, fields: [[target, length]] },
    { id: section.profile, fields: [[section.width, width], [section.height, height]] },
  ];
  const changes = groups.flatMap(({ id, fields }) => {
    const modified = [];
    for (const [field, value] of fields) {
      if (value.kind !== "real") throw Error("beam.section-dimension");
      const next = ifcNumber(value);
      if (!Number.isFinite(next) || next <= 0) throw Error("beam.section-dimension");
      if (next !== field.value) modified.push({ index: field.index, value });
    }
    return modified.length ? [{ id, diff: { args: { modified } } }] : [];
  });
  return { entities: { modified: changes } };
}
`;
}
