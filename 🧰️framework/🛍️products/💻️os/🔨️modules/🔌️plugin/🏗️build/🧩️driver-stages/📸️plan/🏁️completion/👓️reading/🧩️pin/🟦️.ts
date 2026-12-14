/** 🧷️ Returns a candidate only when every validated model records the same pin. */
export function unanimousPreparedEmitterPinV1<T extends object>(values:readonly (T|undefined)[]):T|undefined{
 const first=values[0];if(!first||values.some(value=>!value))return undefined;
 const fields=["version","mode","platform","binarySha256","receiptSha256","indexSha256"] as const,expected=first as Record<string,unknown>;
 return values.every(value=>fields.every(field=>(value as Record<string,unknown>)[field]===expected[field]))?first:undefined;
}
