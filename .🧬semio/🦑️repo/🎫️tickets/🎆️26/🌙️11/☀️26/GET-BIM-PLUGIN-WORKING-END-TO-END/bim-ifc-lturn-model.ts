import spec from "./bim-ifc-lturn-spec.ts";
const record=(v:unknown):Record<string,unknown>=>{if(!v||typeof v!=="object"||Array.isArray(v))throw Error("Expected native object");return v as Record<string,unknown>};
function matches(value:unknown,expected:unknown):boolean{
 if(typeof expected==="number")return typeof value==="number"&&Number.isFinite(value)&&Math.abs(value-expected)<=spec.tolerance;
 if(expected&&typeof expected==="object"&&!Array.isArray(expected))return !!value&&typeof value==="object"&&!Array.isArray(value)&&Object.entries(expected).every(([key,want])=>matches((value as Record<string,unknown>)[key],want));
 return value===expected;
}
/** 📐 Verifies the persisted native stair and its imported identity. */
export function verifyIfcLturnModelV1(value:unknown){
 const model=record(value),stairs=record(model.stairs),storeys=record(model.storeys),slabs=record(model.slabs);
 if(Object.keys(stairs).length!==1||!Object.hasOwn(storeys,spec.storeyId)||Object.hasOwn(slabs,spec.landingId))throw Error("Unexpected native staircase population");
 const stair=record(stairs[spec.stairId]);
 if(stair.storey!==spec.storeyId||!matches(stair,spec.stair))throw Error("Native stair differs from the authored IFC");
 return {stairs:1,id:spec.stairId};
}
