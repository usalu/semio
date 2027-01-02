type RecordValue=Record<string,unknown>;
const record=(v:unknown):RecordValue=>{if(!v||typeof v!=="object"||Array.isArray(v))throw new Error("Expected IFC native object");return v as RecordValue;};
const near=(v:unknown,e:number)=>typeof v==="number"&&Number.isFinite(v)&&Math.abs(v-e)<1e-6;

/** 📐 Checks the one horizontal IFC beam against independently measured world geometry. */
export function verifyIfcBeamBodyV1(value:unknown) {
  const model=record(value),beams=record(model.beams),types=record(model.beam_types),storeys=record(model.storeys);
  const id="ifc-0000000000000000000012";
  if(Object.keys(beams).length!==1)throw new Error("Unexpected native beam population");
  const beam=record(beams[id]),line=record(record(beam.axis).Line),start=record(line.start),end=record(line.end);
  if(typeof beam.beam_type!=="string"||typeof beam.storey!=="string")throw new Error("Missing beam type or storey");
  const profile=record(record(record(types[beam.beam_type]).profile).Rectangle),storey=record(storeys[beam.storey]);
  if(!near(start.x,-3.5)||!near(start.y,1.65)||!near(end.x,-1.1)||!near(end.y,1.65)||
    !near(profile.width,.25)||!near(profile.depth,.6)||!near(storey.height,3)||storey.level!==0||
    !near(beam.top_offset,-2.9)||(beam.end_top_offset!==null&&beam.end_top_offset!==undefined))
    throw new Error("Native beam differs from the physical IFC");
  return {beams:1,id};
}
