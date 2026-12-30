/** 🧱 Adds a duplication-only private rectangular slab admission. */
function replace(source:string,before:string,after:string):string{if(source.split(before).length!==2)throw Error("slab.duplicate-seam: "+before);return source.replace(before,after)}
export function applySlabInspection(source:string):string{
 source=replace(source,'beamDuplicateMaterial = false): Promise<ExtrusionDepth | undefined>','beamDuplicateMaterial = false, slabDuplicate = false): Promise<ExtrusionDepth | undefined>');
 source=replace(source,'const profile = (product.name === "IFCBEAM" || columnSafe)','const profile = (product.name === "IFCBEAM" || columnSafe || product.name === "IFCSLAB" && slabDuplicate)');
 source=replace(source,'if (value.kind === "reference" && value.value === rectangle.id) sharedProfile = true;','if (value.kind === "reference" && (value.value === rectangle.id || product.name === "IFCSLAB" && slabDuplicate && (value.value === shape.id || value.value === representation.id || value.value === item.id || value.value === productId))) sharedProfile = true;');
 return source;
}
export function applySlabDuplicate(source:string):string{
 const seam='async function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM"|"IFCCOLUMN",source:IfcIoControl,materialGuid?:string):Promise<IfcDiff>{';
 const next='export async function duplicateIfc4x3SlabDiff(snapshot:IfcSnapshot,input:{slabId:bigint;guid:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{\n if(!plain(input,["slabId","guid","offset"]))throw Error("duplicate.input");\n return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.slabId,guid:input.guid,offset:input.offset},"IFCSLAB",source);\n}\nasync function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM"|"IFCCOLUMN"|"IFCSLAB",source:IfcIoControl,materialGuid?:string):Promise<IfcDiff>{';
 source=replace(source,seam,next);
 source=replace(source,'inspectExtrusionDepth(graph.snapshot,wallId,item.id,control,kind==="IFCBEAM")','inspectExtrusionDepth(graph.snapshot,wallId,item.id,control,kind==="IFCBEAM",kind==="IFCSLAB")');
 source=replace(source,'(kind==="IFCCOLUMN"&&!extrusion.section)','((kind==="IFCCOLUMN"||kind==="IFCSLAB")&&!extrusion.section)');
 source=replace(source,' const wall=graph.lookup(wallId);\n if(!wall||wall.name!==kind||wall.complex?.length)throw Error("duplicate.wall");',' const wall=graph.lookup(wallId);\n if(!wall||wall.name!==kind||wall.complex?.length)throw Error("duplicate.wall");\n const sourceGuid=declaredField(wall,"GLOBALID").value;if(kind==="IFCSLAB"&&(sourceGuid?.kind!=="string"||!guidShape.test(sourceGuid.value)))throw Error("duplicate.guid");');
 source=replace(source,'if((kind==="IFCCOLUMN" || kind==="IFCBEAM" && !!extrusion.materialAssignment) && row.complex?.length','if((kind==="IFCCOLUMN" || kind==="IFCSLAB" || kind==="IFCBEAM" && !!extrusion.materialAssignment) && row.complex?.length');
 source=replace(source,'   if(existing?.kind==="string"&&(existing.value===guid||','   if(kind==="IFCSLAB"&&row.id!==wallId&&existing?.kind==="string"&&sourceGuid?.kind==="string"&&existing.value===sourceGuid.value)throw Error("duplicate.guid");\n   if(existing?.kind==="string"&&(existing.value===guid||');
 source=replace(source,' if(!containment||maxIdSeen+7n>maxId||(extrusion.materialAssignment&&!materialRelation))throw Error("duplicate.containment");',' if(!containment||maxIdSeen+7n>maxId||(extrusion.materialAssignment&&!materialRelation))throw Error("duplicate.containment");\n if(kind==="IFCSLAB")for(const args of [graph.snapshot.header.fileDescription,graph.snapshot.header.fileName,graph.snapshot.header.fileSchema])for(const value of entityValues({id:0n,name:"",args,complex:[]})){if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-references",scanned,0);if(value.kind==="reference"&&(value.value===wallId||value.value===containment.id))throw Error("duplicate.association");}');
 return source;
}
