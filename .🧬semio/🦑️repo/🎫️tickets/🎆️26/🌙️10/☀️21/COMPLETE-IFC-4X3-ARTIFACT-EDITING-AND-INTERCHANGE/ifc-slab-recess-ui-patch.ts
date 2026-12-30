export const appPatches: readonly (readonly [string,string])[] = [
  ['insertIfc4x3RectangularSlabCut, removeIfc4x3RectangularSlabCut', 'insertIfc4x3RectangularSlabCut, insertIfc4x3RectangularSlabRecess, removeIfc4x3RectangularSlabCut'],
  ['    slabCutTitle: "Cut slab opening", slabCutApply: "Create slab opening",', '    slabCutTitle: "Cut slab opening", slabCutApply: "Create slab opening",\n    slabCutMode: "Cut type", slabCutThrough: "Through opening", slabCutRecess: "Top recess", slabCutDepth: "Recess depth (m)", slabCutDepthInvalid: "Use a positive recess depth smaller than the slab thickness.",'],
  ['    slabCutTitle: "Deckenöffnung ausschneiden", slabCutApply: "Deckenöffnung erstellen",', '    slabCutTitle: "Deckenöffnung ausschneiden", slabCutApply: "Deckenöffnung erstellen",\n    slabCutMode: "Ausschnittart", slabCutThrough: "Durchgehende Öffnung", slabCutRecess: "Vertiefung von oben", slabCutDepth: "Vertiefungstiefe (m)", slabCutDepthInvalid: "Geben Sie eine positive Vertiefungstiefe kleiner als die Deckendicke ein.",'],
  ['const slabCutWidth = element<HTMLInputElement>("slab-cut-width");', 'const slabCutWidth = element<HTMLInputElement>("slab-cut-width");\nconst slabCutMode = element<HTMLFieldSetElement>("slab-cut-mode");\nconst slabCutRecess = element<HTMLInputElement>("slab-cut-recess");\nconst slabCutDepth = element<HTMLInputElement>("slab-cut-depth");\nconst slabCutDepthField = element("slab-cut-depth-field");'],
  ['      else if (failure instanceof Error && failure.message === "slab-cut.stale") setStatus("slabCutStale");', '      else if (failure instanceof Error && failure.message === "slab-cut.stale") setStatus("slabCutStale");\n      else if (failure instanceof Error && failure.message === "slab-recess.depth") setStatus("slabCutDepthInvalid");'],
  ['    slabOpeningRead.predefinedType !== "OPENING" || slabOpeningRead.placementKind !== "host-relative";', '    (slabOpeningRead.predefinedType !== "OPENING" && slabOpeningRead.predefinedType !== "RECESS") || slabOpeningRead.placementKind !== "host-relative";'],
  ['  element("slab-cut-width-label").textContent = text.slabCutWidth;', '  element("slab-cut-width-label").textContent = text.slabCutWidth;\n  element("slab-cut-mode-label").textContent = text.slabCutMode;\n  element("slab-cut-through-label").textContent = text.slabCutThrough;\n  element("slab-cut-recess-label").textContent = text.slabCutRecess;\n  element("slab-cut-depth-label").textContent = text.slabCutDepth;\n  slabCutDepthField.hidden = !slabCutRecess.checked;\n  slabCutDepth.disabled = !slabCutRecess.checked;'],
  ['slabCutTitle.onclick = event => {', 'slabCutMode.onchange = () => {\n  slabCutDepthField.hidden = !slabCutRecess.checked;\n  slabCutDepth.disabled = !slabCutRecess.checked;\n};\n\nslabCutTitle.onclick = event => {'],
  ['      slabCutWidth.value = String(target.width / 4);', '      slabCutWidth.value = String(target.width / 4);\n      slabCutDepth.value = String(target.depth / 2);'],
  ['  const length = slabCutLength.valueAsNumber, width = slabCutWidth.valueAsNumber;', '  const length = slabCutLength.valueAsNumber, width = slabCutWidth.valueAsNumber;\n  const recess = slabCutRecess.checked, depth = slabCutDepth.valueAsNumber;\n  if (recess && (!Number.isFinite(depth) || depth <= 0 || depth >= target.depth)) { setStatus("slabCutDepthInvalid"); return; }'],
  [`  void operate("applying", async control => {
    const options = editControl(control);
    const original = retainedHistory ? await retainedHistory.readSnapshot(options) : source.snapshot;
    const diff = await insertIfc4x3RectangularSlabCut(original, {
      hostId: target.hostId, position, length, width, openingGuid: newIfcGlobalId(), relationGuid: newIfcGlobalId(),
    }, control);
    const history = retainedHistory ?? await IfcEditHistory.create(original, "persistedLocal", options);
    if (model !== current || current.source !== source || entity.value !== owner) throw new Error("slab-cut.stale");
    const staged = stageEdit(current, control, { product: owner });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
  });`, `  const capturedSnapshot = source.snapshot;
  if (!retainedHistory && !capturedSnapshot) throw new Error("slab-cut.stale");
  const command = { hostId: target.hostId, position, length, width, openingGuid: newIfcGlobalId(), relationGuid: newIfcGlobalId() };
  void operate("applying", async control => {
    const options = editControl(control);
    const history = retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
    const original = await history.readSnapshot(options);
    const diff = recess ? await insertIfc4x3RectangularSlabRecess(original, { ...command, depth }, control) : await insertIfc4x3RectangularSlabCut(original, command, control);
    const check = () => {
      control.signal.throwIfAborted();
      if (model !== current || current.source !== source || source.history !== retainedHistory || source.snapshot !== capturedSnapshot || entity.value !== owner || slabCutOwner !== owner || slabCutRevision !== revision || history.revision !== revision) throw new Error("slab-cut.stale");
    };
    check();
    const staged = stageEdit(current, control, { product: owner });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });
    staged.publish();
    showEdit(current, history, edit);
  });`],
];
export const htmlPatches: readonly (readonly [string,string])[] = [
  ['                  <label><span id="slab-cut-x-label"></span>', '                  <fieldset id="slab-cut-mode"><legend id="slab-cut-mode-label"></legend><label><input id="slab-cut-through" type="radio" name="slab-cut-kind" value="through" checked> <span id="slab-cut-through-label"></span></label><label><input id="slab-cut-recess" type="radio" name="slab-cut-kind" value="recess"> <span id="slab-cut-recess-label"></span></label></fieldset>\n                  <label id="slab-cut-depth-field" hidden><span id="slab-cut-depth-label"></span> <input id="slab-cut-depth" type="number" step="any" required disabled></label>\n                  <label><span id="slab-cut-x-label"></span>'],
];
/** 🧩 Apply exact, unique UI seams to an isolated candidate. */
export function applyRecessUi(source: string, patches: readonly (readonly [string,string])[]): string {
  for (const [before, after] of patches) {
    if (source.split(before).length !== 2) throw Error(`slab-recess.ui-seam: ${before}`);
    source = source.replace(before, after);
  }
  return source;
}
