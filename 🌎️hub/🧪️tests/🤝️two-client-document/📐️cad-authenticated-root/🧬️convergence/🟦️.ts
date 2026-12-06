/** 🔀️ A reconnected author sees every committed event exactly once and in commit order; events of other authors may interleave. */
export function cadEventsConvergedV1(committed:readonly string[],observed:readonly string[]):boolean{
 const seen=new Set<string>();
 for(const id of observed){if(seen.has(id))return false;seen.add(id);}
 let next=0;
 for(const id of observed)if(id===committed[next])next+=1;
 return next===committed.length;
}
