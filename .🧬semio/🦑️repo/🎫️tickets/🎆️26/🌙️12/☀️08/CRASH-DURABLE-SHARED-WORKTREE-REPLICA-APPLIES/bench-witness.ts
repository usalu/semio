import {lstat} from "node:fs/promises";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {book,manifest,files,queue}=tables;
for(const idx of book.packIndexIds()){const n=book.name(idx);const stem=n.replace(/\.[a-z]+$/,"");const rows=[".pack",".idx",".keep",".rev"].map(e=>{const id=book.find(stem+e);return id===undefined?`${e}:none`:`${e}:${manifest.operationAt(id)} files=${files.live(id)?files.operationAt(id)+(files.sameHlcAs(manifest,id)?"=":"!=")+"hlc":"-"} q=${queue.hasId(id)} bytes=${manifest.bytes[id]}`;});
 const local=await lstat("C:/semio/"+stem+".pack").then(i=>i.size,()=>-1);console.log(n.slice(-60),rows.join(" | "),"local",local);}
