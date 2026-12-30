/** 🔲 Adds owned rectangular beam dimensions to the existing extrusion inspector. */
export const beamSectionAppPatches: readonly (readonly [string, string])[] = [
  [
    'import { inspectExtrusionDepth, type ExtrusionDepth } from "./extrusion.ts";',
    'import { beamDimensionsDiff, inspectExtrusionDepth, type BeamSection, type ExtrusionDepth } from "./extrusion.ts";',
  ],
  [
    'inspectGeometry: "Inspect geometry", inspecting: "Inspecting geometry", extrusionDepth: "Extrusion depth (model units)",',
    'inspectGeometry: "Inspect geometry", inspecting: "Inspecting geometry", extrusionDepth: "Extrusion depth (model units)",\n' +
    '    beamLength: "Beam length (model units)", beamProfileWidth: "Section width (model units)", beamProfileHeight: "Section height (model units)",\n' +
    '    beamDimensionsApply: "Apply dimensions", beamSectionUnavailable: "This profile does not have editable section dimensions.", beamSectionOrigin: "The section origin stays fixed when dimensions change.",',
  ],
  [
    'inspectGeometry: "Geometrie untersuchen", inspecting: "Geometrie wird untersucht", extrusionDepth: "Extrusionstiefe (Modelleinheiten)",',
    'inspectGeometry: "Geometrie untersuchen", inspecting: "Geometrie wird untersucht", extrusionDepth: "Extrusionstiefe (Modelleinheiten)",\n' +
    '    beamLength: "Trägerlänge (Modelleinheiten)", beamProfileWidth: "Querschnittsbreite (Modelleinheiten)", beamProfileHeight: "Querschnittshöhe (Modelleinheiten)",\n' +
    '    beamDimensionsApply: "Abmessungen übernehmen", beamSectionUnavailable: "Bei diesem Profil sind die Querschnittsabmessungen nicht bearbeitbar.", beamSectionOrigin: "Beim Ändern der Abmessungen bleibt der Querschnittsursprung fest.",',
  ],
  [
    'const extrusionDepth = element<HTMLInputElement>("extrusion-depth");',
    'const extrusionDepth = element<HTMLInputElement>("extrusion-depth");\n' +
    'const beamSectionFields = element("beam-section-fields");\n' +
    'const beamSectionWidth = element<HTMLInputElement>("beam-section-width");\n' +
    'const beamSectionHeight = element<HTMLInputElement>("beam-section-height");',
  ],
  [
    '  geometryResult.textContent = locale && extrusion === null ? labels[locale].extrusionUnavailable : "";',
    `  beamSectionFields.hidden = !extrusion?.section;
  beamSectionWidth.disabled = beamSectionHeight.disabled = extrusionDepth.disabled || beamSectionFields.hidden;
  if (locale) {
    const text = labels[locale];
    const beam = selected?.typeName === "IFCBEAM";
    element("extrusion-label").textContent = beam ? text.beamLength : text.extrusionDepth;
    extrusionApply.textContent = extrusion?.section ? text.beamDimensionsApply : text.extrusionApply;
    geometryResult.textContent = extrusion === null ? text.extrusionUnavailable :
      beam && extrusion && !extrusion.section ? text.beamSectionUnavailable : "";
  }`,
  ],
  [
    '  reflectPlacement(model?.placementByProduct.get(entity.value));',
    '  reflectBeamSection(extrusion?.section);\n  reflectPlacement(model?.placementByProduct.get(entity.value));',
  ],
  [
    'function reflectPlacement(placement: LocalPlacement | null | undefined): void {',
    `function reflectBeamSection(section: BeamSection | undefined): void {
  beamSectionWidth.value = section ? String(section.width.value) : "";
  beamSectionHeight.value = section ? String(section.height.value) : "";
}

function reflectPlacement(placement: LocalPlacement | null | undefined): void {`,
  ],
  [
    '  element("extrusion-label").textContent = text.extrusionDepth;',
    '  element("beam-section-width-label").textContent = text.beamProfileWidth;\n' +
    '  element("beam-section-height-label").textContent = text.beamProfileHeight;\n' +
    '  element("beam-section-origin").textContent = text.beamSectionOrigin;',
  ],
  [
    '    if (extrusion) current.extrusionByItem.set(extrusion.item, extrusion);',
    `    if (extrusion) {
      current.extrusionByItem.set(extrusion.item, extrusion);
      if (extrusion.section) current.extrusionByItem.set(extrusion.section.profile, extrusion);
    }`,
  ],
  [
    '    reflectPlacement(placement);\n  });\n};\n\nconst propertyEntities',
    '    reflectBeamSection(extrusion?.section);\n    reflectPlacement(placement);\n  });\n};\n\nconst propertyEntities',
  ],
  [
    '      if (target && argumentsChanged?.some(item => item.index === target.index)) affected.push(target);',
    `      if (target && argumentsChanged?.some(({ index }) => change.id === target.item ? index === target.index :
        index === target.section?.width.index || index === target.section?.height.index)) affected.push(target);`,
  ],
  [
    `  const numeric = extrusionDepth.valueAsNumber;
  if (!current || source?.edition !== "IFC4X3_ADD2" || !target) return;
  void operate("applying", async control => {
    const value = ifcReal(numeric);
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, target.domain, value), control, "validate-extrusion-depth");
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control);
    const edit = await history.executeAsync({ mutation: "setEntityValue", id: target.item, index: target.index, path: [], value }, history.revision, options, staged.inspect);`,
    `  const numeric = extrusionDepth.valueAsNumber;
  const sectionSize = [beamSectionWidth.valueAsNumber, beamSectionHeight.valueAsNumber] as const;
  if (!current || source?.edition !== "IFC4X3_ADD2" || !target) return;
  void operate("applying", async control => {
    const value = ifcReal(numeric);
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, target.domain, value), control, "validate-extrusion-depth");
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const revision = history.revision;
    const staged = stageEdit(current, control);
    let edit: IfcEditEvent | undefined;
    if (target.section) {
      const snapshot = await history.readSnapshot(options);
      const fresh = await inspectExtrusionDepth(snapshot, target.product, target.item, control);
      if (model !== current || current.source !== source || entity.value !== String(target.product) ||
        history.revision !== revision || fresh?.section?.profile !== target.section.profile) throw Error("beam.section-unavailable");
      const width = ifcReal(sectionSize[0]), height = ifcReal(sectionSize[1]);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, fresh.section.width.domain, width), control, "validate-beam-width");
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, fresh.section.height.domain, height), control, "validate-beam-height");
      const diff = beamDimensionsDiff(fresh, value, width, height);
      if (!diff.entities?.modified?.length) return;
      edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, staged.inspect);
    } else {
      edit = await history.executeAsync({ mutation: "setEntityValue", id: target.item, index: target.index, path: [], value }, revision, options, staged.inspect);
    }`,
  ],
  [
    '      if (extrusion && depth?.kind === "real") {',
    '      if (extrusion?.item === id && depth?.kind === "real") {',
  ],
  [
    '      const placement = current.placementByPoint.get(id);',
    `      if (extrusion?.section?.profile === id) {
        for (const dimension of [extrusion.section.width, extrusion.section.height]) {
          const value = diff.args?.modified?.find(change => change.index === dimension.index)?.value;
          if (value?.kind === "real") dimension.value = ifcNumber(value);
        }
        if (String(extrusion.product) === entity.value) reflectBeamSection(extrusion.section);
      }
      const placement = current.placementByPoint.get(id);`,
  ],
  ["  const draft = locale && model ? name.value : undefined;","  const draft = locale && model ? name.value : undefined;\n  const beamDraft = locale && model?.extrusionByProduct.get(entity.value)?.section ? [extrusionDepth.value, beamSectionWidth.value, beamSectionHeight.value] as const : undefined;"],
  ["  if (draft !== undefined) name.value = draft;","  if (draft !== undefined) name.value = draft;\n  if (beamDraft) [extrusionDepth.value, beamSectionWidth.value, beamSectionHeight.value] = beamDraft;"],
];

export const beamSectionHtmlPatches: readonly (readonly [string, string])[] = [[
  '                <button type="submit" id="extrusion-apply"></button>',
  `                <div id="beam-section-fields" hidden>
                  <p id="beam-section-origin"></p>
                  <label><span id="beam-section-width-label"></span> <input id="beam-section-width" type="number" step="any" min="0" aria-describedby="beam-section-origin" required></label>
                  <label><span id="beam-section-height-label"></span> <input id="beam-section-height" type="number" step="any" min="0" aria-describedby="beam-section-origin" required></label>
                </div>
                <button type="submit" id="extrusion-apply"></button>`,
]];

/** 🧩 Applies exact source seams for the section controls. */
export function applyBeamSectionUi(source: string, patches: readonly (readonly [string, string])[]): string {
  for (const [before, after] of patches) {
    if (source.split(before).length !== 2) throw Error("beam.section-ui-seam: " + before);
    source = source.replace(before, () => after);
  }
  return source;
}
