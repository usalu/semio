/** 🧭️ Captures visible CAD object identities and placements in a named pane. */
export function cadSceneRowsV1(pane:number,rows:unknown):string[]{
 if(!Number.isSafeInteger(pane)||pane<0||!Array.isArray(rows))throw Error("Invalid CAD scene");
 const seen=new Set<string>();return rows.map(value=>{
  if(!value||typeof value!=="object")throw Error("Invalid CAD object");const row=value as {id?:unknown;position?:unknown;rotation?:unknown;scale?:unknown};
  if(typeof row.id!=="string"||!row.id||seen.has(row.id))throw Error("Invalid CAD object identity");seen.add(row.id);
  for(const [array,length] of [[row.position,3],[row.rotation,4],[row.scale,3]] as const)if(!Array.isArray(array)||array.length!==length||!array.every(Number.isFinite))throw Error("Invalid CAD object placement");
  return JSON.stringify([pane,row.id,row.position,row.rotation,row.scale]);
 }).sort();
}

/** 🧾️ Requires one addition and exact scene restoration after each named action. */
export function cadHistoryArchiveAcceptedV1(before:readonly string[],edited:readonly string[],observed:readonly string[],stage:"edited"|"undo"|"redo"|"restored"):boolean{
 const unique=(rows:readonly string[])=>new Set(rows).size===rows.length;
 if(!before.length||!unique(before)||!unique(edited)||!unique(observed)||edited.length!==before.length+1||!before.every(row=>edited.includes(row)))return false;
 const expected=stage==="undo"?before:edited;return observed.length===expected.length&&expected.every(row=>observed.includes(row));
}
