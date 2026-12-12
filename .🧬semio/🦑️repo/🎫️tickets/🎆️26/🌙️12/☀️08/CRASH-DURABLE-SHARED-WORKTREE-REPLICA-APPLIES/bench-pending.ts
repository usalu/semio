import {openReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const replica=await openReplicaV1({worktree:"C:/t/rpb/wt",storeRoot:"S:\\",originId:"g1-m05",groupId:"g1",lock:false,watch:false},()=>{});
const {book,queue,manifest}=replica;
for(let i=0;i<3;i++){const s=performance.now();const found=new Map<string,unknown>();for(const id of book.stageIds())if(queue.hasId(id))found.set(book.name(id),manifest.entryAt(id));console.log("pending ms",Math.round(performance.now()-s),found.size,"heap",Math.round(process.memoryUsage().heapUsed/1048576));}
process.exit(0);
