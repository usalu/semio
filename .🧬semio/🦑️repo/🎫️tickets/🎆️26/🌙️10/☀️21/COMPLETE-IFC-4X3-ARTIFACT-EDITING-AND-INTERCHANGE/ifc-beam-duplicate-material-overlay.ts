/** 🧱 Extends the proved direct material relationship to private beam duplication. */
function replace(source:string,before:string,after:string):string{if(source.split(before).length!==2)throw Error("beam.duplicate-material-seam: "+before);return source.replace(before,after)}
export function applyBeamMaterialInspection(source:string):string{
 source=replace(source,'renderedItem: bigint, control: IfcIoControl): Promise<ExtrusionDepth | undefined>','renderedItem: bigint, control: IfcIoControl, beamDuplicateMaterial = false): Promise<ExtrusionDepth | undefined>');
 source=replace(source,'  let materialRelation: bigint | undefined;','  let relationshipSafe = columnSafe || (product.name === "IFCBEAM" && beamDuplicateMaterial);\n  let materialRelation: bigint | undefined;');
 source=replace(source,'if (columnSafe && product.name === "IFCCOLUMN" && value.value === productId)','if (relationshipSafe && value.value === productId)');
 source=replace(source,'if (matches !== 1 || references !== 1) columnSafe = false;','if (matches !== 1 || references !== 1) { relationshipSafe = false; if (product.name === "IFCCOLUMN") columnSafe = false; }');
 source=replace(source,'if (value.kind === "reference" && (value.value === productId || value.value === materialRelation)) columnSafe = false;','if (value.kind === "reference" && (value.value === productId || value.value === materialRelation)) { relationshipSafe = false; if (product.name === "IFCCOLUMN") columnSafe = false; }');
 source=replace(source,'const materialAssignment = section && materialRelation !== undefined && materialIdentity !== undefined','const materialAssignment = section && relationshipSafe && materialRelation !== undefined && materialIdentity !== undefined');
 return source;
}
export function applyBeamMaterialDuplicate(source:string):string{
 source=replace(source,'input:{beamId:bigint;guid:string;offset:{x:number;y:number}}','input:{beamId:bigint;guid:string;materialGuid?:string;offset:{x:number;y:number}}');
 source=replace(source,' if(!plain(input,["beamId","guid","offset"]))throw Error("duplicate.input");\n return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.beamId,guid:input.guid,offset:input.offset},"IFCBEAM",source);',' if(!plain(input,["beamId","guid","offset"])&&!plain(input,["beamId","guid","materialGuid","offset"]))throw Error("duplicate.input");\n const materialGuid=input.materialGuid;if(materialGuid!==undefined&&(typeof materialGuid!=="string"||!guidShape.test(materialGuid)||materialGuid===input.guid))throw Error("duplicate.guid");\n return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.beamId,guid:input.guid,offset:input.offset},"IFCBEAM",source,materialGuid);');
 source=replace(source,'inspectExtrusionDepth(graph.snapshot,wallId,item.id,control)','inspectExtrusionDepth(graph.snapshot,wallId,item.id,control,kind==="IFCBEAM")');
 source=replace(source,'if(kind==="IFCCOLUMN" && row.complex?.length','if((kind==="IFCCOLUMN" || kind==="IFCBEAM" && !!extrusion.materialAssignment) && row.complex?.length');
 source=replace(source,'(kind==="IFCCOLUMN"&&existing.value===materialGuid)','((kind==="IFCCOLUMN" || kind==="IFCBEAM" && !!extrusion.materialAssignment)&&existing.value===materialGuid)');
 source=replace(source,'if(kind==="IFCCOLUMN"&&extrusion.materialAssignment?.relation===row.id)','if((kind==="IFCCOLUMN"||kind==="IFCBEAM")&&extrusion.materialAssignment?.relation===row.id)');
 return source;
}
export function applyBeamMaterialDuplicateUi(source:string):string{
 return replace(source,'duplicateIfc4x3BeamDiff(snapshot,{beamId:selected.id,offset,guid},control)','duplicateIfc4x3BeamDiff(snapshot,{beamId:selected.id,offset,guid,materialGuid:newIfcGlobalId()},control)');
}
