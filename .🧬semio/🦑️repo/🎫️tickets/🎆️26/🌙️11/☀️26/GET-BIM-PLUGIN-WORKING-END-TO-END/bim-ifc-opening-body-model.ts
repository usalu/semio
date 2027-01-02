type RecordValue=Record<string,unknown>;
const record=(v:unknown):RecordValue=>{if(!v||typeof v!=="object"||Array.isArray(v))throw new Error("Expected IFC native object");return v as RecordValue;};
const near=(v:unknown,e:number)=>typeof v==="number"&&Number.isFinite(v)&&Math.abs(v-e)<1e-6;

/** 📐 Checks the real void and its corrected host against independently measured IFC geometry. */
export function verifyIfcOpeningBodyV1(value:unknown) {
  const model=record(value),openings=record(model.openings),walls=record(model.walls);
  const id="ifc-0000000000000000000300",host="ifc-00000000000000000000Fe";
  if(Object.keys(openings).length!==1)throw new Error("Unexpected native opening population");
  const opening=record(openings[id]),wall=record(walls[host]),line=record(record(wall.axis).Line),start=record(line.start),end=record(line.end);
  const shape=record(record(opening.kind).Void);
  if(opening.host!==host||wall.location!=="Center"||!near(start.x,-.7)||!near(end.x,0)||!near(start.y,-.02)||!near(end.y,-.02)||
    !near(opening.offset,.45)||!near(opening.sill_override,.5)||!near(shape.width,.2)||!near(shape.height,1))
    throw new Error("Native opening differs from the physical IFC");
  return {openings:1,id,offset:.45};
}
