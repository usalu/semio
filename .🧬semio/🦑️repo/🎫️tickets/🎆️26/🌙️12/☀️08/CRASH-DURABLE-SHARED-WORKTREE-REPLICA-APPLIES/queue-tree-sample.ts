import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {createHash} from "node:crypto";import {readFileSync,existsSync,lstatSync} from "node:fs";
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");
const {queue,manifest,book,files}=tables;const ids=[...queue.snapshot()].filter(id=>!book.name(id).startsWith(".git/")&&manifest.operationAt(id)==="put");
const out:Record<string,number>={};let bytes=0;const origins:Record<string,number>={};
for(let n=0;n<400;n++){const id=ids[Math.floor(n*ids.length/400)]!;const p=book.name(id);const f="C:/semio/"+p;const k=files.live(id)?"known":"unknown";
 let cls:string;if(!existsSync(f))cls="absent";else{try{const same=createHash("sha256").update(readFileSync(f)).digest("hex")===manifest.shaAt(id);cls=same?"identical":"differs"}catch{cls="unreadable"}}
 out[`${k}/${cls}`]=(out[`${k}/${cls}`]??0)+1;bytes+=manifest.bytes[id]??0;const o=manifest.hlcAt(id).split("-").pop()!;origins[o]=(origins[o]??0)+1;}
console.log(JSON.stringify({treePutQueued:ids.length,sample:400,out,avgBytes:Math.round(bytes/400),origins}));
