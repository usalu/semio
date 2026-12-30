/** 🧬 Add a separately owned rectangular beam copy to the existing duplication transaction. */
export function applyBeamDuplicate(source: string): string {
  const replace = (before: string, after: string) => {
    if (source.split(before).length !== 2) throw Error(`beam-duplicate.seam: ${before}`);
    source = source.replace(before, after);
  };
  replace('export async function duplicateIfc4x3WallDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,source:IfcIoControl={}):Promise<IfcDiff>{', `export async function duplicateIfc4x3WallDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,source:IfcIoControl={}):Promise<IfcDiff>{
 return duplicateIfc4x3PrismDiff(snapshot,input,"IFCWALL",source);
}
export async function duplicateIfc4x3BeamDiff(snapshot:IfcSnapshot,input:{beamId:bigint;guid:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{
 if(!plain(input,["beamId","guid","offset"]))throw Error("duplicate.input");
 return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.beamId,guid:input.guid,offset:input.offset},"IFCBEAM",source);
}
async function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM",source:IfcIoControl):Promise<IfcDiff>{`);
  replace('if(!wall||wall.name!=="IFCWALL"||wall.complex?.length)throw Error("duplicate.wall");', 'if(!wall||wall.name!==kind||wall.complex?.length)throw Error("duplicate.wall");');
  replace(' const steps=profile.name===', ' if(kind==="IFCBEAM"&&profile.name!=="IFCRECTANGLEPROFILEDEF")throw Error("duplicate.representation");\n const steps=profile.name===');
  replace(' if(coordinates.some(value=>!Number.isFinite(value)))throw Error("duplicate.offset");', ' if(coordinates.some(value=>!Number.isFinite(value)) || kind==="IFCBEAM" && (offset.x!==0 && coordinates[0]===location.coordinates[0] || offset.y!==0 && coordinates[1]===location.coordinates[1]))throw Error("duplicate.offset");');
  replace('  const copied=structuredClone(original),id=++maxIdSeen;', '  if(maxIdSeen===maxId)throw Error("duplicate.containment");\n  const copied=structuredClone(original),id=++maxIdSeen;');
  replace(` const nextPoint=clone(point,{COORDINATES:{kind:"aggregate",value:coordinates.map(ifcReal)}});
 const nextAxis=clone(axis,{LOCATION:reference(nextPoint)});
 const nextLocal=clone(local,{RELATIVEPLACEMENT:reference(nextAxis)});
 const nextItem=clone(item,{});`, ` const copyReference=(value:IfcValue|undefined,name:string):IfcValue=>{
  const row=graph.lookup(refId(value)??0n);
  if(!row||row.name!==name||row.complex?.length)throw Error("duplicate.representation");
  return reference(clone(row,{}));
 };
 const copyAxis=(original:IfcEntity,expected:"IFCAXIS2PLACEMENT2D"|"IFCAXIS2PLACEMENT3D"):bigint=>{
  if(original.name!==expected||original.complex?.length)throw Error("duplicate.representation");
  const changes:Record<string,IfcValue>={LOCATION:copyReference(declaredField(original,"LOCATION").value,"IFCCARTESIANPOINT")};
  for(const field of original.name==="IFCAXIS2PLACEMENT3D"?["AXIS","REFDIRECTION"]:["REFDIRECTION"]){
   const value=declaredField(original,field).value;
   if(value?.kind!=="unset")changes[field]=copyReference(value,"IFCDIRECTION");
  }
  return clone(original,changes);
 };
 const nextPoint=clone(point,{COORDINATES:{kind:"aggregate",value:coordinates.map(ifcReal)}});
 const axisChanges:Record<string,IfcValue>={LOCATION:reference(nextPoint)};
 if(kind==="IFCBEAM")for(const field of ["AXIS","REFDIRECTION"]){const value=declaredField(axis,field).value;if(value?.kind!=="unset")axisChanges[field]=copyReference(value,"IFCDIRECTION");}
 const nextAxis=clone(axis,axisChanges);
 const nextLocal=clone(local,{RELATIVEPLACEMENT:reference(nextAxis)});
 const itemChanges:Record<string,IfcValue>={};
 if(kind==="IFCBEAM"){
  const position=declaredField(profile,"POSITION").value,profileChanges:Record<string,IfcValue>={};
  if(position?.kind!=="unset"){const profileAxis=graph.lookup(refId(position)??0n);if(!profileAxis)throw Error("duplicate.representation");profileChanges.POSITION=reference(copyAxis(profileAxis,"IFCAXIS2PLACEMENT2D"));}
  itemChanges.SWEPTAREA=reference(clone(profile,profileChanges));
  itemChanges.EXTRUDEDDIRECTION=copyReference(declaredField(item,"EXTRUDEDDIRECTION").value,"IFCDIRECTION");
  const solidPosition=declaredField(item,"POSITION").value;
  if(solidPosition?.kind!=="unset"){const solidAxis=graph.lookup(refId(solidPosition)??0n);if(!solidAxis)throw Error("duplicate.representation");itemChanges.POSITION=reference(copyAxis(solidAxis,"IFCAXIS2PLACEMENT3D"));}
 }
 const nextItem=clone(item,itemChanges);`);
  return source;
}
