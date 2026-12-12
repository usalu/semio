import {readFile} from "node:fs/promises";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;const ids=[...queue.snapshot()].filter(id=>book.name(id).startsWith(".git/objects/")&&manifest.operationAt(id)==="put");
for(const c of [8,32,96]){
 const pick=Array.from({length:c*6},()=>ids[Math.floor(Math.random()*ids.length)]!);let next=0,bytes=0;const s=performance.now();
 await Promise.all(Array.from({length:c},async()=>{for(;;){const id=pick[next++];if(id===undefined)return;try{bytes+=(await readFile(blobPathV1("S:\\",manifest.entryAt(id).sha256!))).length;}catch{}}}));
 const ms=performance.now()-s;console.log("conc",c,"n",pick.length,"ms",Math.round(ms),"per s",Math.round(pick.length/ms*1000),"KB",Math.round(bytes/1024));
}
