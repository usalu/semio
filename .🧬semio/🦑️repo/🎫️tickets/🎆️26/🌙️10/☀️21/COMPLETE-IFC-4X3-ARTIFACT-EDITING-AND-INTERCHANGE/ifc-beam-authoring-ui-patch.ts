export const beamAppPatches: readonly (readonly [string,string])[] = [
  ['prismColumn: "Column",', 'prismColumn: "Column", prismBeam: "Beam", beamCreate: "Create beam", beamDefault: "New beam", beamWidth: "Section width (m)", beamHeight: "Section height (m)", beamX: "Centre X (m)", beamY: "Centre Y (m)", beamNote: "The beam runs along storey X, with its bottom at the storey elevation.",'],
  ['prismColumn: "Stütze",', 'prismColumn: "Stütze", prismBeam: "Träger", beamCreate: "Träger erstellen", beamDefault: "Neuer Träger", beamWidth: "Querschnittsbreite (m)", beamHeight: "Querschnittshöhe (m)", beamX: "Mitte X (m)", beamY: "Mitte Y (m)", beamNote: "Der Träger verläuft entlang der Geschoss-X-Achse; seine Unterseite liegt auf Geschosshöhe.",'],
  ['column: ["0.4", "0.4", "3"] } as const;', 'column: ["0.4", "0.4", "3"], beam: ["4", "0.3", "0.5"] } as const;'],
  ['  element("prism-column").textContent = text.prismColumn;', '  element("prism-column").textContent = text.prismColumn;\n  element("prism-beam").textContent = text.prismBeam;'],
  ['  const slab = activePrism === "slab", column = activePrism === "column";', '  const slab = activePrism === "slab", column = activePrism === "column", beam = activePrism === "beam";'],
  ['  element("wall-length-label").textContent = column ? text.columnWidth : text.wallLength;', '  element("wall-length-label").textContent = column ? text.columnWidth : text.wallLength;\n  element("wall-x-label").textContent = beam ? text.beamX : text.wallX;\n  element("wall-y-label").textContent = beam ? text.beamY : text.wallY;\n  element("prism-beam-note").hidden = !beam;\n  element("prism-beam-note").textContent = text.beamNote;'],
  ['column ? text.columnDepth : slab ? text.slabWidth : text.wallThickness', 'beam ? text.beamWidth : column ? text.columnDepth : slab ? text.slabWidth : text.wallThickness'],
  ['slab ? text.slabThickness : text.wallHeight', 'beam ? text.beamHeight : slab ? text.slabThickness : text.wallHeight'],
  ['column ? text.columnDefault : slab ? text.slabDefault : text.wallDefault', 'beam ? text.beamDefault : column ? text.columnDefault : slab ? text.slabDefault : text.wallDefault'],
  ['column ? text.columnCreate : slab ? text.slabCreate : text.wallCreate', 'beam ? text.beamCreate : column ? text.columnCreate : slab ? text.slabCreate : text.wallCreate'],
  ['next !== "wall" && next !== "slab" && next !== "column"', 'next !== "wall" && next !== "slab" && next !== "column" && next !== "beam"'],
  ['      else if (failure instanceof Error && failure.message === "slab-cut.stale") setStatus("slabCutStale");', '      else if (failure instanceof Error && failure.message === "slab-cut.stale") setStatus("slabCutStale");\n      else if (failure instanceof Error && failure.message === "beam.stale") setStatus("beamStale");'],
  ['beamNote: "The beam runs along storey X, with its bottom at the storey elevation.",', 'beamNote: "The beam runs along storey X, with its bottom at the storey elevation.", beamStale: "The document or destination changed. Review the beam and retry.",'],
  ['beamNote: "Der Träger verläuft entlang der Geschoss-X-Achse; seine Unterseite liegt auf Geschosshöhe.",', 'beamNote: "Der Träger verläuft entlang der Geschoss-X-Achse; seine Unterseite liegt auf Geschosshöhe.", beamStale: "Das Dokument oder Zielgeschoss wurde geändert. Prüfen Sie den Träger und versuchen Sie es erneut.",'],
  [`  void operate("applying", async control => {
    const options = editControl(control);
    const original = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const diff = original.entities.length`, `  if (input.kind === "beam") {
    const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision ?? 0, selectedStorey = prismStorey.value;
    if (!retainedHistory && !capturedSnapshot) return;
    const guid = newIfcGlobalId(), containmentGuid = newIfcGlobalId();
    const guids = { project: newIfcGlobalId(), site: newIfcGlobalId(), building: newIfcGlobalId(), storey: newIfcGlobalId(), wall: newIfcGlobalId(), projectSite: newIfcGlobalId(), siteBuilding: newIfcGlobalId(), buildingStorey: newIfcGlobalId(), containment: newIfcGlobalId() };
    const spatialNames = { project: text.projectDefault, site: text.siteDefault, building: text.buildingDefault, storey: text.storeyDefault };
    void operate("applying", async control => {
      const options = editControl(control);
      const history = retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
      const original = await history.readSnapshot(options);
      const diff = original.entities.length
        ? await runIfcIoSteps(insertIfc4x3WallSteps(original, { ...input, ...(storeyId === undefined ? {} : { storeyId }), guid, containmentGuid }), control, "beam-authoring")
        : createIfc4x3WallDiff(original, { ...input, firstId: 1n, guids, spatialNames });
      const check = () => {
        control.signal.throwIfAborted();
        if (model !== current || current.source !== source || source.history !== retainedHistory || source.snapshot !== capturedSnapshot || prismStorey.value !== selectedStorey || history.revision !== revision) throw new Error("beam.stale");
      };
      check();
      const staged = stageEdit(current, control);
      const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });
      staged.publish();
      showEdit(current, history, edit);
    });
    return;
  }
  void operate("applying", async control => {
    const options = editControl(control);
    const original = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const diff = original.entities.length`],
];
export const beamHtmlPatches: readonly (readonly [string,string])[] = [
  ['                  <option value="column" id="prism-column"></option>', '                  <option value="column" id="prism-column"></option>\n                  <option value="beam" id="prism-beam"></option>'],
  ['                <label id="prism-storey-field"', '                <p id="prism-beam-note" hidden></p>\n                <label id="prism-storey-field"'],
];
/** 🧩 Apply unique seams to an isolated prism candidate. */
export function applyBeamUi(source: string, patches: readonly (readonly [string,string])[]): string {
  for (const [before, after] of patches) {
    if (source.split(before).length !== 2) throw Error(`beam.ui-seam: ${before}`);
    source = source.replace(before, after);
  }
  return source;
}
