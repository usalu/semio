import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const paths=localPathsV1("C:/semio"),tables=tablesV1();
await loadLocal(paths,tables,"read");
const {queue,manifest,book,files}=tables;const mix:Record<string,number>={};const byOrigin:Record<string,number>={};let sample:string[]=[];
for(const id of queue.snapshot()){const name=book.name(id);const op=manifest.operationAt(id);const cls=name.startsWith(".git/objects/pack/")?"pack":name.startsWith(".git/objects/")?"loose":name.startsWith(".git/")?"git-other":"tree";const k=`${cls}/${op}/${files.live(id)?"known":"unknown"}`;mix[k]=(mix[k]??0)+1;const o=manifest.hlcAt(id).split("-").pop()!;byOrigin[o]=(byOrigin[o]??0)+1;if(sample.length<4&&cls==="loose"&&op==="delete")sample.push(name+" "+manifest.hlcAt(id));}
console.log(JSON.stringify({mix,byOrigin,sample},null,1));
