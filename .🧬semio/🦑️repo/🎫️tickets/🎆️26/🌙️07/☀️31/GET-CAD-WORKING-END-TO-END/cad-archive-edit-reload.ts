/** 🗃️ Verify an edited archive was restored after the browser was reloaded. */
export function archiveEditReloadAccepted(before:string[],edited:string[],restored:string[],state:string):boolean {
 return before.length>0&&new Set(before).size===before.length&&new Set(edited).size===edited.length&&edited.length===before.length+1&&before.every(id=>edited.includes(id))&&edited.length===restored.length&&edited.every((id,index)=>id===restored[index])&&state==="ready";
}

/** 🧭 Observe persisted CAD object IDs and placements, excluding transient presentation state. */
export function archiveVisibleState(pane:number,rows:unknown):string[] {
 if(!Number.isInteger(pane)||pane<0||!Array.isArray(rows))throw new Error("invalid scene");
 const seen=new Set<string>();
 return rows.map(value=>{
  if(!value||typeof value!=="object")throw new Error("invalid instance");
  const row=value as {id?:unknown;position?:unknown;rotation?:unknown;scale?:unknown};
  if(typeof row.id!=="string"||!row.id||seen.has(row.id))throw new Error("invalid or duplicate object id");seen.add(row.id);
  for(const [array,length] of [[row.position,3],[row.rotation,4],[row.scale,3]] as const)if(!Array.isArray(array)||array.length!==length||!array.every(Number.isFinite))throw new Error("invalid placement");
  return JSON.stringify([pane,row.id,row.position,row.rotation,row.scale]);
 }).sort();
}
