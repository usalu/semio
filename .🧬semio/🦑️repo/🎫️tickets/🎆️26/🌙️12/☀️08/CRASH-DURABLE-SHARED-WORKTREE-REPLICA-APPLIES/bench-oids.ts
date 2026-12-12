import {writeFileSync} from "node:fs";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;const out:string[]=[];
for(const id of queue.snapshot()){const p=book.name(id);if(p.startsWith(".git/objects/")&&p.length===54&&manifest.operationAt(id)==="put"&&Math.random()<0.01)out.push(p.slice(13,15)+p.slice(16));}
writeFileSync("C:/t/rpb/oids.txt",out.join("\n")+"\n");console.log(out.length);
