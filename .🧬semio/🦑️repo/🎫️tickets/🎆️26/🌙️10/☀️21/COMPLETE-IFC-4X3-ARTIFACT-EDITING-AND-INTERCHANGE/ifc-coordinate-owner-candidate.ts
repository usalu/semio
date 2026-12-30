/** 🧷 Research-only owner of same-parse coordinate evidence and revision-fenced events. */
export async function openIfcCoordinateCarrier(text:string,control:IfcIoControl={}) {
 const scope=captureIfcIoControlScope(control);control=scope.control;
 const parsed=await parseIfcCoordinatesInternal(text,control,true),snapshot=parsed.snapshot;
 const names=new Map(snapshot.entities.filter(entity=>["IFCWALL","IFCPROJECT","IFCMATERIAL"].includes(entity.name)&&!entity.complex?.length).map(entity=>[entity.id,entity.name==="IFCMATERIAL"?0:2]));
 const options={signal:control.signal,yieldEvery:control.batchSize,onProgress:control.progress},history=await IfcEditHistory.create(snapshot,"persistedLocal",options),coordinates=parsed.coordinates;
 let pending=false;
 const safeMetadata=(diff:IfcDiff):boolean=>{
  if(Object.keys(diff).some(key=>key!=="entities"))return false;
  const entities=diff.entities;if(!entities||Object.keys(entities).some(key=>key!=="modified")||!entities.modified?.length)return false;
  for(const entry of entities.modified){const patch=entry.diff;if(!names.has(entry.id)||Object.keys(patch).some(key=>key!=="args")||!patch.args||Object.keys(patch.args).some(key=>key!=="modified")||!patch.args.modified?.length)return false;for(const value of patch.args.modified)if(value.index!==names.get(entry.id)||value.value.kind!=="string")return false;}
  return true;
 };
 const run=async(action:()=>Promise<IfcEditEvent|undefined>)=>{if(pending)throw Error("coordinate.owner.busy");pending=true;try{const event=await action();if(event&&!safeMetadata(event.diff))coordinates.clear();return !!event;}finally{if(control.signal?.aborted)coordinates.clear();pending=false;}};
 return Object.freeze({
  inspect:async(id:bigint,revision:number)=>{if(control.signal?.aborted){coordinates.clear();return;}if(pending||revision!==history.revision)return;const rows=coordinates.get(id);return rows?.map(row=>row.slice());},
  snapshot:async()=>{if(pending)throw Error("coordinate.owner.busy");return await history.readSnapshot(options);},
  apply:async(mutation:Ifc4x3Mutation,revision:number)=>run(()=>history.executeAsync(mutation,revision,options)),
  undo:async(revision:number)=>run(()=>history.undoAsync(revision,options)),
  redo:async(revision:number)=>run(()=>history.redoAsync(revision,options)),
 });
}
