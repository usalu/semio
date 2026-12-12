import {readdirSync} from "node:fs";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {book,manifest,files,queue}=tables;
const dir="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/";
let n=0;
for(const id of manifest.ids()){const p=book.name(id);if(p.startsWith(dir)&&!p.slice(dir.length).includes("/tests/")&&p.length<dir.length+40&&(queue.hasId(id))){console.log("queued",p.slice(dir.length),manifest.operationAt(id),manifest.hlcAt(id),files.live(id)?files.entryAt(id).sha256?.slice(0,8):"-");n++;}}
console.log(n);
for(const e of ["🟦️.ts","📶️protocol/🟦️.ts","🪨️loose-drain/🟦️.ts"]){const id=book.find(dir+e);console.log(e,id,id===undefined?"":manifest.hlcAt(id)+" q="+queue.hasId(id)+" files="+(files.live(id)?files.entryAt(id).sha256?.slice(0,8):"-")+" manifest="+manifest.shaAt(id)?.slice(0,8));}
