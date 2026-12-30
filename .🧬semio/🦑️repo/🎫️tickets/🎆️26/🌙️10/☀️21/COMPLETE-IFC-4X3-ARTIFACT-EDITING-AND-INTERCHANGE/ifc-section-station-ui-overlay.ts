/** 🎛️ Adds private native station editing to the existing geometry workflow. */
import assert from "node:assert/strict";
const once=(source:string,old:string,next:string)=>{assert.equal(source.split(old).length,2,old);return source.replace(old,()=>next)};
export function stationHtml(source:string):string{
 return once(source,'              <span id="placement-result" role="status" hidden></span>',`              <form id="station-form" hidden>
                <label><span id="station-start-label"></span> <input id="station-start" type="number" min="0" step="any" required></label>
                <label><span id="station-end-label"></span> <input id="station-end" type="number" min="0" step="any" required></label>
                <button id="station-apply" type="submit"></button>
              </form>
              <span id="placement-result" role="status" hidden></span>`)
}
export function stationApp(source:string):string{
 source=once(source,'import { inspectLocalPlacement, localPlacementMutation, placementCoordinates, type LocalPlacement } from "./local-placement.ts";',`import { inspectLocalPlacement, localPlacementMutation, placementCoordinates, type LocalPlacement } from "./local-placement.ts";
import {inspectSectionStationEdit,sectionStationDiff,type IfcSectionStationEdit} from "./section-station-edit.ts";`);
 source=once(source,'  placementByProduct: Map<string, LocalPlacement | null>; placementByPoint: Map<bigint, LocalPlacement>;',`  stationByProduct: Map<string, IfcSectionStationEdit | null>; stationByPoint: Map<bigint, IfcSectionStationEdit>;
  placementByProduct: Map<string, LocalPlacement | null>; placementByPoint: Map<bigint, LocalPlacement>;`);
 source=once(source,'const placementForm = element<HTMLFormElement>("placement-form");',`const stationForm=element<HTMLFormElement>("station-form"),stationStart=element<HTMLInputElement>("station-start"),stationEnd=element<HTMLInputElement>("station-end"),stationApply=element<HTMLButtonElement>("station-apply");
const placementForm = element<HTMLFormElement>("placement-form");`);
 source=once(source,'"property-form","extrusion-form","placement-form"','"property-form","extrusion-form","station-form","placement-form"');
 source=once(source,' const placement=current.placementByProduct.get(entity.value);if(placement&&!placementForm.hidden',` const station=current.stationByProduct.get(entity.value);if(station&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,station.stations[0].value)||numericGeometryDraftChanged(stationEnd,station.stations[1].value)))return true;
 const placement=current.placementByProduct.get(entity.value);if(placement&&!placementForm.hidden`);
 source=once(source,'  const placement = model?.placementByProduct.get(entity.value);\n  geometryGroup.hidden',`  const placement = model?.placementByProduct.get(entity.value);
  const station=model?.stationByProduct.get(entity.value);
  geometryGroup.hidden`);
 source=once(source,'  extrusionForm.hidden = !extrusion;',`  stationForm.hidden=!station;
  stationStart.disabled=stationEnd.disabled=stationApply.disabled=locked||opening||!station;
  if(station){stationStart.max=stationEnd.max=String(station.length);}
  if(locale){element("station-start-label").textContent=locale==="de"?"Beginn (Modelleinheiten)":"Start (model units)";element("station-end-label").textContent=locale==="de"?"Ende (Modelleinheiten)":"End (model units)";stationApply.textContent=locale==="de"?"Stationen übernehmen":"Apply stations";}
  extrusionForm.hidden = !extrusion;`);
 source=once(source,'    geometryResult.textContent = extrusion === null ? text.extrusionUnavailable :','    geometryResult.textContent = extrusion === null && !station ? text.extrusionUnavailable :');
 source=once(source,'function readEntity(resetField = false, preferredProperty?: string): void {','function readEntity(resetField = false, preferredProperty?: string, preserveStation = false): void {');
 source=once(source,'  reflectPlacement(model?.placementByProduct.get(entity.value));',`  const station=model?.stationByProduct.get(entity.value);
  if(!preserveStation){stationStart.value=station?String(station.stations[0].value):"";stationEnd.value=station?String(station.stations[1].value):"";stationStart.setCustomValidity("");stationEnd.setCustomValidity("");}
  reflectPlacement(model?.placementByProduct.get(entity.value));`);
 source=once(source,'"extrusionByProduct" | "extrusionByItem" | "placementByProduct"','"extrusionByProduct" | "extrusionByItem" | "stationByProduct" | "stationByPoint" | "placementByProduct"');
 source=once(source,'extrusionByProduct: new Map(), extrusionByItem: new Map(), placementByProduct:', 'extrusionByProduct: new Map(), extrusionByItem: new Map(), stationByProduct:new Map(), stationByPoint:new Map(), placementByProduct:');
 source=once(source,'  const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision;\n  const initiallyFocused = document.activeElement === inspectGeometry',`  const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision;
  const priorStation=current.stationByProduct.get(id),stationVersion=formDraftVersions.get(stationForm)??0,stationBefore=[stationStart.value,stationEnd.value,stationStart.validity.badInput,stationEnd.validity.badInput] as const;
  const initiallyFocused = document.activeElement === inspectGeometry`);
 source=once(source,'    const placement = await inspectLocalPlacement(snapshot, product, control);',`    const station=mesh?await inspectSectionStationEdit(snapshot,product,mesh.entityId,control):undefined;
    const placement = await inspectLocalPlacement(snapshot, product, control);`);
 source=once(source,'    current.extrusionByProduct.set(id, extrusion ?? null);',`    if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||retainedHistory?.revision!==revision||entity.value!==id)return;
    const preserveStation=!!priorStation&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,priorStation.stations[0].value)||numericGeometryDraftChanged(stationEnd,priorStation.stations[1].value)||(formDraftVersions.get(stationForm)??0)!==stationVersion||stationBefore[0]!==stationStart.value||stationBefore[1]!==stationEnd.value||stationBefore[2]!==stationStart.validity.badInput||stationBefore[3]!==stationEnd.validity.badInput);
    if(preserveStation&&(!station||station.item!==priorStation.item||station.directrix!==priorStation.directrix||station.length!==priorStation.length||station.stations.some((slot,i)=>slot.id!==priorStation.stations[i]!.id||slot.index!==priorStation.stations[i]!.index||slot.value!==priorStation.stations[i]!.value)))return;
    if(priorStation)for(const slot of priorStation.stations)if(current.stationByPoint.get(slot.id)===priorStation)current.stationByPoint.delete(slot.id);
    current.stationByProduct.set(id,station??null);if(station)for(const slot of station.stations)current.stationByPoint.set(slot.id,station);
    if(!preserveStation){stationStart.value=station?String(station.stations[0].value):"";stationEnd.value=station?String(station.stations[1].value):"";}
    current.extrusionByProduct.set(id, extrusion ?? null);`);
 source=once(source,'    completed = !!extrusion;','    completed = !!extrusion;');
 source=once(source,'    if (!completed || !initiallyFocused || interrupted || !reveal.signal || reveal.signal.aborted ||',`    if(!completed&&initiallyFocused&&!interrupted&&reveal.signal&&!reveal.signal.aborted&&model===current&&current.source===source&&source.history===retainedHistory&&source.snapshot===capturedSnapshot&&retainedHistory?.revision===revision&&entity.value===id&&committedEntity===id&&current.stationByProduct.get(id)&&!stationForm.hidden&&!stationStart.disabled){stationStart.scrollIntoView({block:"nearest",inline:"nearest",behavior:"auto"});stationStart.focus({preventScroll:true});return;}
    if (!completed || !initiallyFocused || interrupted || !reveal.signal || reveal.signal.aborted ||`);
 source=once(source,'      else if (failure instanceof Error && failure.message === "grid.axisStale") setStatus("gridStale");',`      else if(failure instanceof Error&&failure.message==="section.station-unavailable")setStatus("error",locale==="de"?"Die Stationen oder ihre Vorschau haben sich geändert. Bitte erneut prüfen.":"The stations or their preview changed. Inspect them again.");
      else if (failure instanceof Error && failure.message === "grid.axisStale") setStatus("gridStale");`);
 source=once(source,'openingTextOwner?: string; columnSection?:','openingTextOwner?: string; sectionStation?: { product: bigint; item: bigint }; columnSection?:');
 source=once(source,'  let staged: {','  const stationStageVersion=formDraftVersions.get(stationForm)??0;\n  let staged: {');
 source=once(source,'    propertyOnly: boolean;\n  } | undefined;',`    inspectedStations?: {previous:IfcSectionStationEdit;next:IfcSectionStationEdit}[];
    retainedStation?: {proof:IfcSectionStationEdit;keepDraft:boolean};
    propertyOnly: boolean;
  } | undefined;`);
 source=once(source,'    const moved: LocalPlacement[] = [];','    const moved: LocalPlacement[] = [];\n    const affectedStations=new Set<IfcSectionStationEdit>(),possibleStationChanges=new Set<bigint>();');
 source=once(source,'      const placement = current.placementByPoint.get(change.id);',`      const placement = current.placementByPoint.get(change.id);
      const station=current.stationByPoint.get(change.id);
      if(station&&change.diff.args?.modified?.some(({index})=>station.stations.some(slot=>slot.id===change.id&&slot.index===index)))affectedStations.add(station);
      if(!station&&change.diff.args?.modified?.some(({index,value})=>index===0&&value.kind==="typedValue"&&value.value.name==="IFCLENGTHMEASURE"))possibleStationChanges.add(change.id);`);
 source=once(source,'    const needsPreview = focus.openingRelation !== undefined || affected.length > 0',`    let stationSnapshot:IfcSnapshot|undefined;
    if(possibleStationChanges.size){
      stationSnapshot=await snapshot();
      for(let i=0;i<stationSnapshot.entities.length;i++){
        if(i%1024===0)await ifcCheckpoint(control,"station-history",i,stationSnapshot.entities.length);
        const candidate=stationSnapshot.entities[i]!;if(possibleStationChanges.has(candidate.id)&&candidate.name==="IFCPOINTBYDISTANCEEXPRESSION")geometryChange=true;
      }
    }
    const needsPreview = focus.openingRelation !== undefined || affected.length > 0`);
 source=once(source,'    const source = await snapshot();\n    const structure = structural', '    const source = stationSnapshot??await snapshot();\n    const structure = structural');
 source=once(source,'const needsPreview = focus.openingRelation !== undefined || affected.length > 0', 'const needsPreview = focus.sectionStation !== undefined || affectedStations.size > 0 || focus.openingRelation !== undefined || affected.length > 0');
 source=once(source,'    const visibility = preview && await applyModelVisibility(',`    const inspectedStations:{previous:IfcSectionStationEdit;next:IfcSectionStationEdit}[]=[];
    for(const previous of affectedStations){
      const next=await inspectSectionStationEdit(source,previous.product,previous.item,control);
      if(!next||preview?.products.get(String(previous.product))?.entityId!==previous.item)throw Error("section.station-unavailable");
      inspectedStations.push({previous,next});
    }
    if(focus.sectionStation&&preview?.products.get(String(focus.sectionStation.product))?.entityId!==focus.sectionStation.item)throw Error("section.station-unavailable");
    const visibility = preview && await applyModelVisibility(`);
 source=once(source,'    staged = { preview, visibility, structure, preferred, inspectedPlacement, inspectedProperties, propertyOnly };',`    const previousStation=structure?current.stationByProduct.get(entity.value):undefined;
    const stationDirty=!!previousStation&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,previousStation.stations[0].value)||numericGeometryDraftChanged(stationEnd,previousStation.stations[1].value));
    let retainedStation:{proof:IfcSectionStationEdit;keepDraft:boolean}|undefined;
    if(previousStation&&preferred===entity.value&&committedEntity===entity.value){
      const proof=await inspectSectionStationEdit(source,previousStation.product,previousStation.item,control);
      if(proof&&products.get(preferred)?.entityId===proof.item&&proof.directrix===previousStation.directrix&&proof.length===previousStation.length&&proof.stations.every((slot,i)=>slot.id===previousStation.stations[i]!.id&&slot.index===previousStation.stations[i]!.index&&slot.value===previousStation.stations[i]!.value))retainedStation={proof,keepDraft:stationDirty};
    }
    if(stationDirty&&!retainedStation)throw Error("section.station-unavailable");
    staged = { preview, visibility, structure, preferred, inspectedPlacement, inspectedProperties, inspectedStations, retainedStation, propertyOnly };`);
 source=once(source,'        current.extrusionByProduct.clear();','        current.stationByProduct.clear();current.stationByPoint.clear();\n        current.extrusionByProduct.clear();');
 source=once(source,'      if (staged.preferred && staged.inspectedPlacement !== undefined) {',`      if(staged.retainedStation){const proof=staged.retainedStation.proof;current.stationByProduct.set(String(proof.product),proof);for(const slot of proof.stations)current.stationByPoint.set(slot.id,proof);}
      if (staged.preferred && staged.inspectedPlacement !== undefined) {`);
 source=once(source,'        readEntity(!preserveOpeningText, focus.property === undefined ? undefined : String(focus.property));','        readEntity(!preserveOpeningText, focus.property === undefined ? undefined : String(focus.property),staged.retainedStation?.keepDraft===true);');
 source=once(source,'    if (staged.preview) scheduleSectionDraw();',`    for(const {previous,next} of staged.inspectedStations??[]){
      current.stationByProduct.set(String(next.product),next);for(const slot of next.stations)current.stationByPoint.set(slot.id,next);
      if(entity.value===String(next.product)&&(formDraftVersions.get(stationForm)??0)===stationStageVersion){
        if(!numericGeometryDraftChanged(stationStart,previous.stations[0].value))stationStart.value=String(next.stations[0].value);
        if(!numericGeometryDraftChanged(stationEnd,previous.stations[1].value))stationEnd.value=String(next.stations[1].value);
      }
    }
    if (staged.preview) scheduleSectionDraw();`);
 source=once(source,'function openingOtherDraftsPending(current: Model): boolean {',`function openingOtherDraftsPending(current: Model): boolean {
  const station=current.stationByProduct.get(entity.value);if(station&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,station.stations[0].value)||numericGeometryDraftChanged(stationEnd,station.stations[1].value)))return true;`);
 const handler=`stationStart.oninput=stationEnd.oninput=()=>{stationStart.setCustomValidity("");stationEnd.setCustomValidity("");};
stationForm.onsubmit=event=>{
 event.preventDefault();const current=model,source=current?.source,id=committedEntity,target=current?.stationByProduct.get(id);
 if(!current||source?.edition!=="IFC4X3_ADD2"||!target||entity.value!==id)return;
 const values=[stationStart.valueAsNumber,stationEnd.valueAsNumber] as const;
 if(!Number.isFinite(values[0])||!Number.isFinite(values[1])||values[0]<0||values[0]>=values[1]||values[1]>target.length){stationEnd.setCustomValidity(locale==="de"?"Beginn und Ende müssen innerhalb der Achse aufsteigend sein.":"Start and end must increase within the axis.");stationEnd.reportValidity();return;}
 const retained=source.history,captured=source.snapshot,revision=retained?.revision??0;
 void operate("applying",async control=>{
  const options=editControl(control),history=retained??(captured?await IfcEditHistory.create(captured,"persistedLocal",options):undefined);if(!history)return;
  const check=()=>{control.signal.throwIfAborted();if(model!==current||current.source!==source||source.history!==retained||source.snapshot!==captured||entity.value!==id||committedEntity!==id||history.revision!==revision)throw Error("section.station-unavailable")};
  check();const snapshot=await history.readSnapshot(options);const fresh=await inspectSectionStationEdit(snapshot,target.product,target.item,control);check();
  if(!fresh||fresh.directrix!==target.directrix||fresh.length!==target.length||fresh.stations.some((slot,i)=>slot.id!==target.stations[i]!.id||slot.index!==target.stations[i]!.index||slot.value!==target.stations[i]!.value))throw Error("section.station-unavailable");
  const diff=sectionStationDiff(fresh,values);if(!diff.entities?.modified?.length){reconcileUnloadProtection();return;}
  const staged=stageEdit(current,control,{sectionStation:{product:target.product,item:target.item}});
  const edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);check()});
  staged.publish();showEdit(current,history,edit);
 });
};

`;
 return once(source,'placementForm.onsubmit = event => {',handler+'placementForm.onsubmit = event => {');
}
