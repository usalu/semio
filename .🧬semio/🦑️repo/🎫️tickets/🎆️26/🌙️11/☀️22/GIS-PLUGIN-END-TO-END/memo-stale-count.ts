import {readAdmissionMemoV1,ownersOfAdmissionMemoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import {observationsHold} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs";
const memo=await readAdmissionMemoV1(process.argv[2]!,process.argv[3]!,()=>true);if(!memo)throw Error("no memo");
const entries:any[]=[];for await(const e of ownersOfAdmissionMemoV1(memo))entries.push(e);entries.sort((a,b)=>b.rows.length-a.rows.length);
const out:any[]=[];
for(const entry of entries.slice(0,Number(process.argv[4]??6))){
 const stale:any[]=[],t=performance.now();
 const ok=await observationsHold(entry.rows,64,new Set(),new Set(),undefined,(row:any)=>{stale.push(row);},undefined,true);
 const byKind=new Map<string,number>();for(const r of stale)byKind.set(r.kind,(byKind.get(r.kind)??0)+1);
 out.push({owner:entry.suffix.split("\0")[0],refs:entry.rows.length,holds:ok,stale:stale.length,kinds:Object.fromEntries(byKind),sample:stale.slice(0,3).map((r:any)=>r.kind+" "+String(r.path).slice(-70)),seconds:Math.round((performance.now()-t)/100)/10});
}
console.log(JSON.stringify(out,null,1));process.exit(0);
