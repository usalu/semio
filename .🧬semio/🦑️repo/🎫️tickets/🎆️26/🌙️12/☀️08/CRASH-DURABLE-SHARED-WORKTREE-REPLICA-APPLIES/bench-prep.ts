import {existsSync,mkdirSync,copyFileSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {applyOrderV1,loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const src="C:/semio",dst="C:/t/rpb/wt",take=Number(process.argv[2]??4000);
const tables=tablesV1();await loadLocal(localPathsV1(dst),tables,"read");
const {queue,book,manifest}=tables;
const items=queue.snapshot();
const e1=new TextEncoder().encode(".git/objects/"),e2=new TextEncoder().encode(".git/");
const top=applyOrderV1(items,id=>book.name(id),manifest.ms,take,id=>book.hasPrefix(id,e1)?3:book.hasPrefix(id,e2)?2:undefined);
let copied=0,absent=0,git=0;const byOp:Record<string,number>={};
for(const id of top){const p=book.name(id);byOp[manifest.operationAt(id)+(p.startsWith(".git/objects/")?":obj":p.startsWith(".git/")?":git":":wt")]=(byOp[manifest.operationAt(id)+(p.startsWith(".git/objects/")?":obj":p.startsWith(".git/")?":git":":wt")]??0)+1;
 const s=join(src,p),d=join(dst,p);if(!existsSync(s)){absent++;continue;}
 if(existsSync(d))continue;mkdirSync(dirname(d),{recursive:true});copyFileSync(s,d);copied++;}
console.log(JSON.stringify({queue:items.length,top:top.length,copied,absent,byOp}));
