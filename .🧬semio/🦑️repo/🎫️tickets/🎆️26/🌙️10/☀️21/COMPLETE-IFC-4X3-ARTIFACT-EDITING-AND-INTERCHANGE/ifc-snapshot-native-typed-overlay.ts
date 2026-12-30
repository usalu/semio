/** 🛂 Refuse opaque geometry objects before attempting key enumeration. */
import assert from "node:assert/strict";
export function typedSource(source:string):string{
 const old='if(Array.isArray(value)&&value.length>limit.edges)throw new SnapshotBatchFallback("related array too large");';
 const next='if(!Array.isArray(value)&&Object.getPrototypeOf(value)!==Object.prototype)throw new SnapshotBatchFallback("related non-plain object");'+old;
 assert.equal(source.split(old).length,2,"related-object anchor");return source.replace(old,()=>next);
}
