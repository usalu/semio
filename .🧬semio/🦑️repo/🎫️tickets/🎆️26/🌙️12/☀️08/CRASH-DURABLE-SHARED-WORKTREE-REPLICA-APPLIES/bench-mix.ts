import {existsSync,statSync} from "node:fs";
import {join} from "node:path";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;const items=queue.snapshot();
const c:Record<string,number>={};let present=0,sized=0,n=0;const sample:number[]=[];
for(const id of items){const p=book.name(id),op=manifest.operationAt(id);const k=op+":"+(p.startsWith(".git/objects/pack/")?"pack":p.startsWith(".git/objects/")?"obj":p.startsWith(".git/")?"git":"wt");c[k]=(c[k]??0)+1;
 if(k==="put:obj"&&(Math.random()<0.003)){n++;const f=join("C:/semio",p);if(existsSync(f)){present++;if(statSync(f).size===manifest.bytes[id])sized++;}}}
console.log(JSON.stringify({c,sampledObj:n,present,sized}));
