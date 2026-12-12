import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,readFileSync,writeFileSync,chmodSync} from "node:fs";
import {dirname,join} from "node:path";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const root="C:/semio",store=(JSON.parse(readFileSync(join(root,".cache/f/machine.json"),"utf8")) as {storeRoot:string}).storeRoot;
const needle=process.argv[2]!,dry=process.argv[3]==="dry";
const tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");
const {manifest,book,queue}=tables;let installed=0,missing=0,same=0;
for(const id of queue.snapshot()){
 const path=book.name(id);if(!path.includes(needle)||path.startsWith(".git/")||path.startsWith(".cache/"))continue;
 const entry=manifest.entryAt(id);
 if(entry.operation!=="put"){console.log("skip",entry.operation,path);continue;}
 const target=join(root,path),blob=blobPathV1(store,entry.sha256!);
 if(!existsSync(blob)){missing++;console.log("NO BLOB",path);continue;}
 const bytes=readFileSync(blob);
 if(createHash("sha256").update(bytes).digest("hex")!==entry.sha256){missing++;console.log("BAD BLOB",path);continue;}
 if(existsSync(target)&&createHash("sha256").update(readFileSync(target)).digest("hex")===entry.sha256){same++;continue;}
 if(existsSync(target)){console.log("EXISTS-DIFFERENT (kept)",path);continue;}
 if(!dry){mkdirSync(dirname(target),{recursive:true});writeFileSync(target,bytes);if(entry.executable)chmodSync(target,0o755);}
 installed++;console.log(dry?"would install":"installed",path,bytes.length);
}
console.log(JSON.stringify({installed,same,missing}));
