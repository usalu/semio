/** 🧬 Duplicates a proven private upright rectangular column. */
function replace(source: string, before: string, after: string): string {
 if(source.split(before).length!==2)throw Error("column.duplicate-seam: "+before);
 return source.replace(before,after);
}
export function applyColumnDuplicate(source: string): string {
 const seam='async function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM",source:IfcIoControl):Promise<IfcDiff>{';
 const entry='export async function duplicateIfc4x3ColumnDiff(snapshot:IfcSnapshot,input:{columnId:bigint;guid:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{\n if(!plain(input,["columnId","guid","offset"]))throw Error("duplicate.input");\n return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.columnId,guid:input.guid,offset:input.offset},"IFCCOLUMN",source);\n}\nasync function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM"|"IFCCOLUMN",source:IfcIoControl):Promise<IfcDiff>{';
 source=replace(source,seam,entry);
 source=replace(source,' if(identifier?.kind!=="string"||identifier.value.toUpperCase()!=="BODY"||type?.kind!=="string"||type.value.toUpperCase()!=="SWEPTSOLID"||!await inspectExtrusionDepth(graph.snapshot,wallId,item.id,control))throw Error("duplicate.representation");',' const extrusion=await inspectExtrusionDepth(graph.snapshot,wallId,item.id,control);\n if(identifier?.kind!=="string"||identifier.value.toUpperCase()!=="BODY"||type?.kind!=="string"||type.value.toUpperCase()!=="SWEPTSOLID"||!extrusion||(kind==="IFCCOLUMN"&&!extrusion.section))throw Error("duplicate.representation");');
 const token='kind==="IFCBEAM"';if(source.split(token).length!==5)throw Error("column.duplicate-kind-seams");source=source.replaceAll(token,'kind!=="IFCWALL"');
 source=replace(source,'  if(ifcIsSubtype(row.name,"IFCROOT")){','  if(kind==="IFCCOLUMN" && row.complex?.length && (ifcIsSubtype(row.name,"IFCROOT") || row.complex.some(part=>ifcIsSubtype(part.name,"IFCROOT"))))throw Error("duplicate.guid");\n  if(ifcIsSubtype(row.name,"IFCROOT")){');
 return source;
}
