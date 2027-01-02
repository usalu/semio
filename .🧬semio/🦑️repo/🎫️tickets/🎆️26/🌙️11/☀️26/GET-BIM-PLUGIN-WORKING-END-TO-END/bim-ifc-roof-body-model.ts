type RecordValue=Record<string,unknown>;
const record=(v:unknown):RecordValue=>{if(!v||typeof v!=="object"||Array.isArray(v))throw new Error("Expected IFC native object");return v as RecordValue;};
const near=(v:unknown,e:number)=>typeof v==="number"&&Number.isFinite(v)&&Math.abs(v-e)<1e-6;

/** 📐 Checks the imported roof against the independently measured physical IFC solid. */
export function verifyIfcRoofBodyV1(value:unknown) {
  const model=record(value),roofs=record(model.roofs),types=record(model.roof_types),storeys=record(model.storeys);
  const id="ifc-0000000000000000000302";
  if(Object.keys(roofs).length!==1)throw new Error("Unexpected native roof population");
  const roof=record(roofs[id]);
  if(typeof roof.roof_type!=="string"||typeof roof.storey!=="string")throw new Error("Missing roof type or storey");
  const roofType=record(types[roof.roof_type]),storey=record(storeys[roof.storey]);
  if(!Array.isArray(roofType.layers)||!Array.isArray(roof.footprint))throw new Error("Missing roof geometry");
  const thickness=roofType.layers.reduce((sum:number,layer:unknown)=>{const v=record(layer).thickness;return typeof v==="number"&&Number.isFinite(v)&&v>0?sum+v:NaN;},0);
  const expected=[[0,0],[2,0],[2,1],[0,1]];
  if(roof.shape!=="Flat"||!near(storey.height,3)||storey.level!==0||!near(roof.base_offset??0,0)||
    !near(roof.overhang??0,0)||!near(thickness,.2)||roof.footprint.length!==expected.length||
    !roof.footprint.every((vertex:unknown,index:number)=>{const v=record(vertex),point=record(v.point);return near(point.x,expected[index][0])&&near(point.y,expected[index][1])&&near(v.bulge??0,0);}))
    throw new Error("Native roof differs from the physical IFC");
  return {roofs:1,id,base:3};
}
