/** 🎯️ Requires the touched result to change the graph to a nonempty selection. */
export function changedSelectionV1(before:unknown,after:unknown):boolean{
 if(!before||typeof before!=="object"||!after||typeof after!=="object")return false;
 const a=(before as {selectedIds?:unknown}).selectedIds,b=(after as {selectedIds?:unknown}).selectedIds;
 return Array.isArray(a)&&Array.isArray(b)&&b.length>0&&b.every(id=>typeof id==="string"&&id.length>0)&&JSON.stringify(a)!==JSON.stringify(b);
}
