/** 📏 Adds a read-only wall-only dimension admission without changing generic edits. */
function replace(source:string,before:string,after:string):string{if(source.split(before).length!==2)throw Error("wall.dimensions-seam: "+before);return source.replace(before,after)}
export function applyWallDimensionsInspection(source:string):string{
 source=replace(source,'beamDuplicateMaterial = false, slabDuplicate = false): Promise<ExtrusionDepth | undefined>','beamDuplicateMaterial = false, slabDuplicate = false, wallDimensions = false): Promise<ExtrusionDepth | undefined>');
 source=replace(source,'product.name === "IFCSLAB" && slabDuplicate) ? byId.get','product.name === "IFCSLAB" && slabDuplicate || product.name === "IFCWALL" && wallDimensions) ? byId.get');
 source=replace(source,'product.name === "IFCSLAB" && slabDuplicate && (value.value === shape.id','(product.name === "IFCSLAB" && slabDuplicate || product.name === "IFCWALL" && wallDimensions) && (value.value === shape.id');
 return source;
}
export function applyWallDimensionsAuthority(source:string):string{
 const marker='async function prepareIfc4x3Prism(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:';
 const entry='export async function inspectIfc4x3WallDimensions(snapshot:IfcSnapshot,wallId:bigint,source:IfcIoControl={}):Promise<ExtrusionDepth>{const result=await prepareIfc4x3Prism(snapshot,{wallId,guid:"0000000000000000000000",offset:{x:0,y:0}},"IFCWALL",source,undefined,true);if(!result.extrusion)throw Error("wall.dimensions-unavailable");return result.extrusion;}\n'+marker;
 source=replace(source,marker,entry);
 source=replace(source,'kind==="IFCBEAM",kind==="IFCSLAB")','kind==="IFCBEAM",kind==="IFCSLAB",kind==="IFCWALL"&&admissionOnly)');
 source=replace(source,'((kind==="IFCCOLUMN"||kind==="IFCSLAB")&&!extrusion.section)','((kind==="IFCCOLUMN"||kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&!extrusion.section)');
 source=replace(source,'if(kind==="IFCSLAB"&&(sourceGuid?.kind!=="string"||!guidShape.test(sourceGuid.value)))','if((kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&(sourceGuid?.kind!=="string"||!guidShape.test(sourceGuid.value)))');
 source=replace(source,'if(kind==="IFCSLAB"&&admissionOnly){','if((kind==="IFCSLAB"||kind==="IFCWALL")&&admissionOnly){');
 source=replace(source,'kind==="IFCCOLUMN" || kind==="IFCSLAB" || kind==="IFCBEAM"','kind==="IFCCOLUMN" || kind==="IFCSLAB" || kind==="IFCWALL"&&admissionOnly || kind==="IFCBEAM"');
 source=replace(source,'if(kind==="IFCSLAB"&&row.id!==wallId','if((kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&row.id!==wallId');
 source=replace(source,'if(kind==="IFCSLAB")for(const args of [graph.snapshot.header.fileDescription','if(kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)for(const args of [graph.snapshot.header.fileDescription');
 const start=source.indexOf('if((kind==="IFCSLAB"||kind==="IFCWALL")&&admissionOnly){'),end=source.indexOf("\n const coordinates=",start);if(start<0||end<0)throw Error("wall.orientation-seam");let block=source.slice(start,end).replaceAll('throw Error("slab.dimensions-unavailable")','throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable")');block=replace(block,'if(!validRectangularExtrusionPreview(mesh))','if(kind==="IFCWALL"){const profilePosition=declaredField(profile,"POSITION").value;if(!profilePosition)throw Error("wall.dimensions-unavailable");const inner=ifcMultiply(position.kind==="unset"?ifcIdentity():graph.axis(position),profilePosition.kind==="unset"?ifcIdentity():graph.axis(profilePosition));if(!inner.every(Number.isFinite)||inner[1]!==0||inner[4]!==0||inner[0]===0||inner[5]===0)throw Error("wall.dimensions-unavailable");}if(!validRectangularExtrusionPreview(mesh))');source=source.slice(0,start)+block+source.slice(end);
 return source;
}
