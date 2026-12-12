import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;let n=0,q=0;const t=performance.now();for(const id of book.stageIds()){n++;if(queue.hasId(id))q++;}
console.log(JSON.stringify({stage:n,queued:q,ms:performance.now()-t}));
const s=performance.now();let c=0;for(const id of book.stageIds())if(queue.hasId(id)){c+=book.name(id).length;manifest.entryAt(id);}console.log("pending-like ms",performance.now()-s);
