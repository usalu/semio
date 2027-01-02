import { ifcColumnPlacementExpectedV1 as expected } from "./bim-ifc-column-placement-fixture.ts";

type RecordValue = Record<string, unknown>;
const near = (value: unknown, target: number) => typeof value === "number" && Number.isFinite(value) && Math.abs(value-target) <= 0.000002;
function record(value: unknown): RecordValue {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("Expected a native model record");
  return value as RecordValue;
}
function member(map: RecordValue, key: unknown): RecordValue {
  if (typeof key !== "string" || !Object.hasOwn(map,key)) throw new Error("Missing native model key " + String(key));
  return record(map[key]);
}

/** 🪪 Verifies untagged IFC columns through their exact imported geometry and IDs. */
export function verifyIfcColumnPlacementV1(value: unknown): Readonly<{ columns: number; skipped: number }> {
  const model=record(value),columns=record(model.columns),types=record(model.column_types),storeys=record(model.storeys);
  if (Object.keys(columns).length !== expected.accepted.length) throw new Error("Unexpected imported IFC column population");
  let storey:string|undefined;
  for (const product of expected.accepted) {
    const row=member(columns,"ifc-"+product.guid),position=record(row.position),type=member(types,row.column_type),profile=record(record(type.profile).Rectangle),top=record(record(row.top).Unconnected);
    if ("ifcTypeGuid" in product && (row.column_type!=="ifc-"+product.ifcTypeGuid || type.name!==product.ifcTypeName)) throw new Error("Native IFC column type differs: "+product.guid);
    if (typeof row.storey!=="string" || !Object.hasOwn(storeys,row.storey) || storey!==undefined && storey!==row.storey ||
        row.name!==product.name || !near(position.x,product.position[0]) || !near(position.y,product.position[1]) ||
        !near(row.base_offset,product.baseOffset) || !near(top.height,product.height) ||
        typeof row.rotation!=="number" || !near(Math.cos(row.rotation),Math.cos(product.rotation)) || !near(Math.sin(row.rotation),Math.sin(product.rotation)) ||
        typeof profile.width!=="number" || profile.width<=0 || typeof profile.depth!=="number" || profile.depth<=0 ||
        !near(profile.width,product.width) || !near(profile.depth,product.depth)) throw new Error("Native IFC column differs: "+product.guid);
    storey=row.storey;
  }
  for(const product of expected.skipped) if(Object.hasOwn(columns,"ifc-"+product.guid)) throw new Error("Unsupported tilted column was imported");
  return {columns:expected.accepted.length,skipped:expected.skipped.length};
}
