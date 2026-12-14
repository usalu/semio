/** ⏪ Puts back the pre-revert content of paths a bulk revert left untouched since: only when the local file still hashes to the reverted content and the store blob hashes to the head it displaced; the replaced file is kept under the backup dir.
 * Usage: node restore-reverted.mjs <still-reverted.json> <backup-dir> [--apply] [store=S:/v1]
 */
import {readFileSync,writeFileSync,mkdirSync,existsSync,renameSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,dirname} from "node:path";
const [list,backup,flag,store="S:/v1"]=process.argv.slice(2),apply=flag==="--apply",root="C:/semio";
const sha=b=>createHash("sha256").update(b).digest("hex");
let done=0,skipped=0;
for(const row of JSON.parse(readFileSync(list,"utf8"))){const file=join(root,row.path),want=row.previous.sha;
 const local=existsSync(file)?readFileSync(file):null;
 if(!local||sha(local)!==row.window.sha){console.log("skip changed",row.path);skipped++;continue;}
 const blobPath=join(store,"blobs",want.slice(0,2),want);
 const content=existsSync(blobPath)?readFileSync(blobPath):null;
 if(!content||sha(content)!==want){console.log("skip blob",row.path);skipped++;continue;}
 if(apply){const kept=join(backup,row.path);mkdirSync(dirname(kept),{recursive:true});writeFileSync(kept,local);const tmp=file+".restore-tmp";writeFileSync(tmp,content);renameSync(tmp,file);}
 done++;}
console.log(apply?"restored":"would restore",done,"skipped",skipped);
