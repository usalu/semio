import {readFile,stat} from "node:fs/promises";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;const ids=[...queue.snapshot()].filter(id=>book.name(id).startsWith(".git/objects/")&&manifest.operationAt(id)==="put");
const pick=Array.from({length:60},()=>ids[Math.floor(Math.random()*ids.length)]!);
const lat:number[]=[];
for(const id of pick){const s=performance.now();try{await readFile(blobPathV1("S:\\",manifest.entryAt(id).sha256!));}catch(e){}lat.push(performance.now()-s);}
lat.sort((a,b)=>a-b);console.log("serial read ms p50",lat[30],"p90",lat[54],"max",lat[59],"mean",lat.reduce((a,b)=>a+b)/60);
const s=performance.now();await Promise.all(pick.map(id=>readFile(blobPathV1("S:\\",manifest.entryAt(id).sha256!)).catch(()=>{})));console.log("parallel60 ms",performance.now()-s);
