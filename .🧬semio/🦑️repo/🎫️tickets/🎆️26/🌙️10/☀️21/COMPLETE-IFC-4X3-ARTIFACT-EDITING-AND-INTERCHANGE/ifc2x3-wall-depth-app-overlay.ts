/** 🧱 Exposes a proved native IFC2X3 wall depth through the shared geometry editor. */
import assert from "node:assert/strict";

const replace=(s:string,a:string,b:string)=>{
  assert.equal(s.split(a).length,2,"Wall depth presentation anchor");
  return s.replace(a,()=>b);
};

export function applyWallDepthApp(base:string){
  let s=base;
  const valueLabel='  ["ifc.depth.value",{en:"Enter a positive finite depth in metres.",de:"Geben Sie eine positive endliche Tiefe in Metern ein."}],';
  const unitLabel=valueLabel.replace("in metres","in the displayed project unit").replace("in Metern","in der angezeigten Projekteinheit");
  s=replace(s,valueLabel,"  [\"ifc.wall-depth.unsupported\",{en:\"This wall needs one private rectangular body and a separate axis for depth editing.\",de:\"Für die Tiefenbearbeitung braucht diese Wand einen eindeutig zugeordneten Rechteckkörper und eine separate Achse.\"}],\n  [\"ifc.wall-depth.value\",{en:\"Enter a positive finite depth in the displayed project unit.\",de:\"Geben Sie eine positive endliche Tiefe in der angezeigten Projekteinheit ein.\"}],\n  [\"ifc.wall-depth.stale\",{en:\"The wall changed. Read its depth again before applying the edit.\",de:\"Die Wand hat sich geändert. Lesen Sie ihre Tiefe erneut ab, bevor Sie die Änderung übernehmen.\"}],\n  [\"ifc.wall-depth.capacity\",{en:\"This session has reached its limit of 32 wall depth edits. Export and reopen the IFC to continue.\",de:\"Diese Sitzung hat die Grenze von 32 Wandtiefenänderungen erreicht. Exportieren und öffnen Sie die IFC-Datei erneut.\"}],\n"+unitLabel);

  const label='const depthInspect=document.createElement("button")';
  s=replace(s,label,`const wallDepthUnits=new WeakMap<Model,number>();
const depthUnitSymbols:Readonly<Record<number,string>>={[-18]:"am",[-15]:"fm",[-12]:"pm",[-9]:"nm",[-6]:"µm",[-3]:"mm",[-2]:"cm",[-1]:"dm",0:"m",1:"dam",2:"hm",3:"km",6:"Mm",9:"Gm",12:"Tm",15:"Pm",18:"Em"};
const depthUnitSymbol=(scale:number)=>depthUnitSymbols[scale]??("10^"+scale+" m");
`+label);
  s=replace(s,'const depthVisible=source?.edition==="IFC4"&&selected?.typeName==="IFCCOLUMN";','const wallDepthVisible=source?.edition==="IFC2X3"&&selected?.typeName==="IFCWALLSTANDARDCASE";const depthVisible=wallDepthVisible||source?.edition==="IFC4"&&selected?.typeName==="IFCCOLUMN";');
  s=replace(s,'source.edition==="IFC4"&&!!source.session.revision&&!!model.placed&&entity.value===committedEntity','(source.edition==="IFC4"||wallDepthVisible&&wallDepthUnits.has(model))&&!!source.session.revision&&!!model.placed&&entity.value===committedEntity');
  s=replace(s,'depthUnit=depthScale===1?"m"','inspectedWallUnit=model&&wallDepthVisible?wallDepthUnits.get(model):undefined,depthUnit=inspectedWallUnit!==undefined?depthUnitSymbol(inspectedWallUnit):depthScale===1?"m"');
  s=replace(s,'change.kind==="material-replacement"||change.kind==="column-depth")&&earlierProperties.hasDraft()','change.kind==="material-replacement"||change.kind==="column-depth"||change.kind==="wall-depth")&&earlierProperties.hasDraft()');
  s=replace(s,'change.kind==="column-depth"||change.kind==="type-property"','change.kind==="column-depth"||change.kind==="wall-depth"||change.kind==="type-property"');
  s=s.replaceAll("stageColumnDepth","stageEditionDepth");
  s=replace(s,'if(matching.length!==1||String(matching[0]!.entityId)!==String(representation))throw Error("ifc.depth.scene-owner");','if(matching.length>1||matching.length===1&&String(matching[0]!.entityId)!==String(representation)||matching.length===0&&(!(command.kind==="undo"||command.kind==="redo")||!view.limited))throw Error("ifc.depth.scene-owner");');
  s=replace(s,'Extract<EditionChange,{kind:"column-depth"}>','Extract<EditionChange,{kind:"column-depth"|"wall-depth"}>');
  const start=s.indexOf("depthInspect.onclick="),end=s.indexOf("function replayEdit",start);
  assert.ok(start>=0&&end>start);
  let controls=s.slice(start,end);
  assert.equal(controls.split('source?.edition!=="IFC4"').length,3);
  controls=controls.replaceAll('source?.edition!=="IFC4"','!source||source.edition==="IFC4X3_ADD2"');
  controls=replace(controls,'const result=await source.session.inspectColumnDepthAtRevision(revision,BigInt(id),requestId,control);','const result=await (source.edition==="IFC2X3"?source.session.inspectWallDepthAtRevision(revision,BigInt(id),requestId,control):source.session.inspectColumnDepthAtRevision(revision,BigInt(id),requestId,control));');
  const u0=controls.indexOf("const units:Record<number,string>"),u1=controls.indexOf("depthInspectionValue={kind:\"value\"",u0);
  assert.ok(u0>=0&&u1>u0);
  controls=controls.slice(0,u0)+'if(source.edition==="IFC2X3"){wallDepthUnits.set(current,result.scale10);updateControls();}const unit=depthUnitSymbol(result.scale10);'+controls.slice(u1);
  controls=replace(controls,'command:Extract<EditionEdit,{kind:"setColumnDepth"}>={kind:"setColumnDepth",product:BigInt(id),value},fresh=','fresh=');
  controls=replace(controls,'const accepted=await source.session.setColumnDepthStagedAtRevision(revision,command,(scene,representation)=>stageEditionDepth(current,view,scene,representation,command,control),fresh,control);if(accepted)clearDepthDraft()',
    'const product=BigInt(id);if(source.edition==="IFC2X3"){const command={kind:"setWallDepth",product,value} as const;if(await source.session.setWallDepthStagedAtRevision(revision,command,(scene,representation)=>stageEditionDepth(current,view,scene,representation,command,control),fresh,control))clearDepthDraft();}else{const command={kind:"setColumnDepth",product,value} as const;if(await source.session.setColumnDepthStagedAtRevision(revision,command,(scene,representation)=>stageEditionDepth(current,view,scene,representation,command,control),fresh,control))clearDepthDraft();}');
  s=s.slice(0,start)+controls+s.slice(end);
  const old='const change=await source.session.historyDepthStaged(command.kind as "undo"|"redo",async(scene,representation)=>{if(!view||!fresh())throw Error("ifc.depth.stale");return stageEditionDepth(current,view,scene,representation,command,control)},fresh,control);';
  s=replace(s,old,'const stage=async(scene:import("../../../../../📐️geometry/🟦️.ts").GeometryScene,representation:bigint)=>{if(!view||!fresh())throw Error("ifc.depth.stale");return stageEditionDepth(current,view,scene,representation,command,control)};const change=await (source.edition==="IFC2X3"?source.session.historyWallDepthStaged(command.kind as "undo"|"redo",stage,fresh,control):source.session.historyDepthStaged(command.kind as "undo"|"redo",stage,fresh,control));');
  s=replace(s,'if(change&&!("kind" in change&&change.kind==="column-depth"))','if(change&&!("kind" in change&&(change.kind==="column-depth"||change.kind==="wall-depth")))');
  return s;
}

export function applyWallDepthDraftReplay(source:string){
  return replace(source,'size===3&&command.kind==="setColumnDepth"&&','size===3&&(command.kind==="setColumnDepth"||command.kind==="setWallDepth")&&').replace('return {kind:"setColumnDepth",product:command.product,value:command.value};','return {kind:command.kind,product:command.product,value:command.value};');
}
