import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {book,manifest,files,queue}=tables;let n=0;
for(const id of queue.snapshot()){const p=book.name(id);if(p.startsWith(".git/")&&!p.startsWith(".git/objects/")||p.startsWith(".git/objects/pack/")){n++;if(n<40)console.log(manifest.operationAt(id),manifest.bytes[id],p.slice(0,90));}}
console.log("git-nonobject queued",n,"queue",queue.size);
