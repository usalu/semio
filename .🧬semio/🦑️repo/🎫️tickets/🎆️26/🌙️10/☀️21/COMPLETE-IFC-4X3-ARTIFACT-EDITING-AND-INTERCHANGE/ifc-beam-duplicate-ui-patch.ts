export const beamDuplicateAppPatches: readonly (readonly [string,string])[] = [
  ['import { duplicateIfc4x3WallDiff } from "./duplicate-wall.ts";', 'import { duplicateIfc4x3WallDiff, duplicateIfc4x3BeamDiff } from "./duplicate-wall.ts";'],
  ['duplicateWall: "Duplicate wall",', 'duplicateWall: "Duplicate wall", duplicateBeam: "Duplicate beam", beamDuplicateUnavailable: "This beam cannot be duplicated safely with its current geometry or relationships.",'],
  ['duplicateWall: "Wand duplizieren",', 'duplicateWall: "Wand duplizieren", duplicateBeam: "Träger duplizieren", beamDuplicateUnavailable: "Dieser Träger kann mit seiner aktuellen Geometrie oder seinen Beziehungen nicht sicher dupliziert werden.",'],
  ['  duplicateWall.hidden = geometryGroup.hidden || selected?.typeName !== "IFCWALL";', '  duplicateWall.hidden = geometryGroup.hidden || (selected?.typeName !== "IFCWALL" && selected?.typeName !== "IFCBEAM");\n  if (locale) { const label = selected?.typeName === "IFCBEAM" ? labels[locale].duplicateBeam : labels[locale].duplicateWall; element("duplicate-wall-title").textContent = label; duplicateApply.textContent = label; }'],
  ['  element("duplicate-wall-title").textContent = text.duplicateWall;', '  element("duplicate-wall-title").textContent = model?.entities.get(entity.value)?.typeName === "IFCBEAM" ? text.duplicateBeam : text.duplicateWall;'],
  ['  duplicateApply.textContent = text.duplicateWall;', '  duplicateApply.textContent = model?.entities.get(entity.value)?.typeName === "IFCBEAM" ? text.duplicateBeam : text.duplicateWall;'],
  ['      else if (failure instanceof Error && failure.message === "duplicate.placement") setStatus("duplicatePlacement");', '      else if (failure instanceof Error && failure.message === "beam-duplicate.unsupported") setStatus("beamDuplicateUnavailable");\n      else if (failure instanceof Error && failure.message === "duplicate.placement") setStatus("duplicatePlacement");'],
  ['selected?.typeName !== "IFCWALL" || duplicateWall.hidden', '(selected?.typeName !== "IFCWALL" && selected?.typeName !== "IFCBEAM") || duplicateWall.hidden'],
  [`  const offset = { x: duplicateX.valueAsNumber, y: duplicateY.valueAsNumber };
  void operate("applying", async control => {`, `  const offset = { x: duplicateX.valueAsNumber, y: duplicateY.valueAsNumber };
  if (selected.typeName === "IFCBEAM") {
    const retainedHistory=source.history, capturedSnapshot=source.snapshot, revision=retainedHistory?.revision ?? 0, owner=entity.value, guid=newIfcGlobalId();
    if (!retainedHistory && !capturedSnapshot) return;
    void operate("applying", async control => {
      const options=editControl(control), history=retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
      const snapshot=await history.readSnapshot(options);
      const diff=await duplicateIfc4x3BeamDiff(snapshot,{beamId:selected.id,offset,guid},control).catch(failure=>{
        if(!control.signal.aborted && failure instanceof Error && failure.message.startsWith("duplicate.")) throw new Error("beam-duplicate.unsupported",{cause:failure});
        throw failure;
      });
      const check=()=>{ control.signal.throwIfAborted(); if(model!==current || current.source!==source || source.history!==retainedHistory || source.snapshot!==capturedSnapshot || entity.value!==owner || history.revision!==revision) throw new Error("beam.stale"); };
      check(); const staged=stageEdit(current,control);
      const edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async (event,snapshot)=>{await staged.inspect(event,snapshot);check();});
      staged.publish(); showEdit(current,history,edit);
    });
    return;
  }
  void operate("applying", async control => {`],
];
/** 🧩 Apply exact duplicate-control seams to a candidate. */
export function applyBeamDuplicateUi(source: string): string {
  for (const [before, after] of beamDuplicateAppPatches) {
    if (source.split(before).length !== 2) throw Error(`beam-duplicate.ui-seam: ${before}`);
    source = source.replace(before, after);
  }
  return source;
}
