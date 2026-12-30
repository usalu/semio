const replace = (source: string, before: string, after: string) => {
 if (source.split(before).length !== 2) throw Error("isolation section anchor");
 return source.replace(before, () => after);
};
export function source(input: string): string {
 let s = replace(input, "isolation?: { id: string; view: Preview; camera: Camera };", "isolation?: { id: string; view: Preview; camera: Camera; placedSection: SectionSettings };");
 s = replace(s, "const bounds = (model?.typePreview?.view ?? model?.placed)?.bounds;", "const bounds = (model?.typePreview?.view ?? placedPreview(model))?.bounds;");
 s = replace(s, "      resetSection();\n      closeIsolation(current);", "      closeIsolation(current);\n      resetSection();");
 s = replace(s, "  current.isolation = undefined;\n  Object.assign(camera, previous.camera);", "  current.isolation = undefined;\n  Object.assign(camera, previous.camera);\n  const { enabled, axis, side, offset } = previous.placedSection;\n  sectionEnabled.checked = enabled;\n  sectionAxis.value = axis;\n  sectionSide.value = side;\n  setSectionRange();\n  sectionOffset.value = offset;\n  updateSectionStatus();");
 s = replace(s, "    current.isolation = { id, camera: { ...camera }, view: isolated };\n    resetMeasurement();", "    const placedSection = { enabled: sectionEnabled.checked, axis: sectionAxis.value, side: sectionSide.value, offset: sectionOffset.value };\n    current.isolation = { id, camera: { ...camera }, view: isolated, placedSection };\n    setSectionRange();\n    resetMeasurement();");
 return s;
}
