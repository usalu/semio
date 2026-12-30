export function applySlabUnitClosure(source:string,fragment:string):string{
 const replace=(text:string,anchor:string,value:string)=>{if(text.split(anchor).length!==2)throw Error(`slab unit seam changed: ${anchor}`);return text.replace(anchor,value);};
 const start=" function* resolveUnit():IfcIoSteps<number>{",end="\n const scale=await runIfcIoSteps";
 if(source.split(start).length!==2||source.split(end).length!==2)throw Error("slab unit generator seam changed");
 const a=source.indexOf(start),b=source.indexOf(end);if(b<=a)throw Error("slab unit generator order changed");
 source=source.slice(0,a)+fragment.trimEnd()+source.slice(b);
 source=replace(source,"import {LengthUnitWork} from ","import {DEFAULT_LENGTH_UNIT_LIMITS,LengthUnitWork} from ");
 source=replace(source,"let project:IfcEntity|undefined,scanned=0;","let project:IfcEntity|undefined,scanned=0,invalidUnitRoster=false;");
 return replace(source,'if(rows.has(row.id))throw Error("slab-opening.identity");','if(typeof row.id!=="bigint"||row.id<1n||row.id>18_446_744_073_709_551_615n)invalidUnitRoster=true;if(rows.has(row.id))throw Error("slab-opening.identity");');
}
