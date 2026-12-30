/** 📐 Checks candidate column preview geometry before native history publication. */
function replace(source: string, before: string, after: string): string {
  if (source.split(before).length !== 2) throw Error("column.finite-preview-seam: " + before);
  return source.replace(before, after);
}

export function applyColumnFinitePreview(source: string): string {
  const anchors = [
    ['import { beamDimensionsDiff, inspectExtrusionDepth,', 'import { beamDimensionsDiff, inspectExtrusionDepth, validRectangularColumnPreview,'],
    ['beamDimensionsApply: "Apply dimensions",', 'columnSectionUnrepresentable: "The edited column section cannot be safely displayed.", beamDimensionsApply: "Apply dimensions",'],
    ['beamDimensionsApply: "Abmessungen übernehmen",', 'columnSectionUnrepresentable: "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden.", beamDimensionsApply: "Abmessungen übernehmen",'],
    ['      else if (failure instanceof Error && failure.message === "beam.stale")', '      else if (failure instanceof Error && failure.message === "column.section-unrepresentable") setStatus("columnSectionUnrepresentable");\n      else if (failure instanceof Error && failure.message === "beam.stale")'],
    ['focus: { product?: string; property?: bigint; openingRelation?: bigint } = {}', 'focus: { product?: string; property?: bigint; openingRelation?: bigint; columnSection?: { product: bigint; item?: bigint } } = {}'],
    ['    const visibility = preview && await applyModelVisibility(preview.view, preview.products, current.visibility?.hidden, control);\n    const products = preview?.products ?? current.productMeshes;', '    if (focus.columnSection) {\n      const { product, item } = focus.columnSection;\n      const mesh = preview?.products.get(String(product));\n      if ((item !== undefined && mesh?.entityId !== item) || !validRectangularColumnPreview(mesh)) throw Error("column.section-unrepresentable");\n    }\n    const visibility = preview && await applyModelVisibility(preview.view, preview.products, current.visibility?.hidden, control);\n    const products = preview?.products ?? current.productMeshes;'],
    ['    const staged = stageEdit(current, control);\n    let edit: IfcEditEvent | undefined;\n    if (target.section) {', '    const columnSection = target.section && current.entities.get(entity.value)?.typeName === "IFCCOLUMN"\n      ? { product: target.product, item: target.item } : undefined;\n    const staged = stageEdit(current, control, { columnSection });\n    let edit: IfcEditEvent | undefined;\n    if (target.section) {'],
    ['      check(); const staged=stageEdit(current,control);\n      const edit=await history.executeAsync', '      check();\n      const copiedColumn = diff.entities?.added?.find(row => row.entity.name === "IFCCOLUMN")?.entity.id;\n      if (selected.typeName === "IFCCOLUMN" && copiedColumn === undefined) throw Error("column-duplicate.unsupported");\n      const staged = stageEdit(current, control, { columnSection: copiedColumn === undefined ? undefined : { product: copiedColumn } });\n      const edit=await history.executeAsync'],
  ] as const;
  return anchors.reduce((text, [before, after]) => replace(text, before, after), source);
}
