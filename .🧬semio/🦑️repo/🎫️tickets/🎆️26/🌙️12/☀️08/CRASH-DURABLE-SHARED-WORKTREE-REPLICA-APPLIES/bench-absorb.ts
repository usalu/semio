import {openReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {absorbLooseV1,localWitnessStemsV1,localWitnessOfV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪨️loose-drain/🟦️.ts";
const replica=await openReplicaV1({worktree:"C:/t/rpb/wt",storeRoot:"C:/t/rpb/store",originId:"g1-m05",groupId:"g1",lock:false,watch:false},()=>{});
const {book,queue,manifest}=replica;
let s=performance.now();console.log("local stems",await localWitnessStemsV1(replica),Math.round(performance.now()-s),"ms");
s=performance.now();const w=await localWitnessOfV1(replica);console.log("local witness objects",w.objects,Math.round(performance.now()-s),"ms");
const ids=[...queue.snapshot()].filter(id=>{const p=book.name(id);return p.startsWith(".git/objects/")&&p.length===54&&manifest.operationAt(id)==="put";});
let yes=0,no=0;s=performance.now();
for(const id of ids.slice(0,20000)){if(await absorbLooseV1(replica,book.name(id)))yes++;else no++;}
const ms=performance.now()-s;console.log(JSON.stringify({objects:ids.length,tried:yes+no,absorbed:yes,notAbsorbed:no,ms:Math.round(ms),perSec:Math.round((yes+no)/ms*1000)}));
process.exit(0);
