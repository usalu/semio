/** 📐 Extends staged rectangular preview checks to beam edits and duplication. */
function replace(source:string,before:string,after:string):string{if(source.split(before).length!==2)throw Error("beam.finite-preview-seam: "+before);return source.replace(before,after);}
export function applyBeamFinitePreview(source:string):string{
 source=replace(source,'columnSectionUnrepresentable: "The edited column section cannot be safely displayed.",','beamSectionUnrepresentable: "The edited beam section cannot be safely displayed.", columnSectionUnrepresentable: "The edited column section cannot be safely displayed.",');
 source=replace(source,'columnSectionUnrepresentable: "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden.",','beamSectionUnrepresentable: "Der geänderte Trägerquerschnitt kann nicht sicher dargestellt werden.", columnSectionUnrepresentable: "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden.",');
 source=replace(source,'      else if (failure instanceof Error && failure.message === "column.section-unrepresentable")','      else if (failure instanceof Error && failure.message === "beam.section-unrepresentable") setStatus("beamSectionUnrepresentable");\n      else if (failure instanceof Error && failure.message === "column.section-unrepresentable")');
 source=replace(source,'columnSection?: { product: bigint; item?: bigint }','columnSection?: { product: bigint; item?: bigint; kind: "beam" | "column" }');
 source=replace(source,'const { product, item } = focus.columnSection;','const { product, item, kind } = focus.columnSection;');
 source=replace(source,'throw Error("column.section-unrepresentable");','throw Error(kind === "beam" ? "beam.section-unrepresentable" : "column.section-unrepresentable");');
 source=replace(source,'    const columnSection = target.section && current.entities.get(entity.value)?.typeName === "IFCCOLUMN"\n      ? { product: target.product, item: target.item } : undefined;',`    const sectionKind = current.entities.get(entity.value)?.typeName;
    const columnSection = target.section && (sectionKind === "IFCCOLUMN" || sectionKind === "IFCBEAM")
      ? { product: target.product, item: target.item, kind: sectionKind === "IFCBEAM" ? "beam" as const : "column" as const } : undefined;`);
 source=replace(source,'      const copiedColumn = diff.entities?.added?.find(row => row.entity.name === "IFCCOLUMN")?.entity.id;\n      if (selected.typeName === "IFCCOLUMN" && copiedColumn === undefined) throw Error("column-duplicate.unsupported");\n      const staged = stageEdit(current, control, { columnSection: copiedColumn === undefined ? undefined : { product: copiedColumn } });',`      const copied = diff.entities?.added?.find(row => row.entity.name === selected.typeName)?.entity.id;
      if (copied === undefined) throw Error(selected.typeName === "IFCCOLUMN" ? "column-duplicate.unsupported" : "beam-duplicate.unsupported");
      const staged = stageEdit(current, control, { columnSection: { product: copied, kind: selected.typeName === "IFCBEAM" ? "beam" : "column" } });`);
 const token="validRectangularColumnPreview";if(source.split(token).length!==3)throw Error("beam.finite-preview-predicate");return source.replaceAll(token,"validRectangularExtrusionPreview");
}
export function renameRectangularPredicate(source:string):string{
 const token="validRectangularColumnPreview";if(source.split(token).length!==2)throw Error("beam.finite-preview-predicate-source");return source.replace(token,"validRectangularExtrusionPreview");
}
