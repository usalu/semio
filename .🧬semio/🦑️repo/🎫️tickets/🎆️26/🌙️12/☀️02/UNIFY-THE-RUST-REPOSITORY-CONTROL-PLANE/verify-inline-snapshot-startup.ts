import assert from "node:assert/strict";
import {constants,copyFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),base=join(import.meta.dir,"🗑️generated/watch-reference"),manifest=join(base,"held.manifest.json");
mkdirSync(base,{recursive:true});copyFileSync(process.argv[2]!,manifest,constants.COPYFILE_FICLONE);
const {snapshotWatchV1,snapshotCutV1}=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts")).href);
const files=snapshotCutV1(base,"held").prints.size;
const request={liveRoot:root,base,manifest,files,command:"run",digest:"checkout",heavyMembers:[],now:()=>1,notice:()=>{throw Error("short command should not publish");}};
for(const eager of [true,false,false,true,true,false]){
 const start=performance.now();
 if(eager)assert.equal(snapshotCutV1(base,"held").prints.size,files);
 const watch=snapshotWatchV1(request);await watch.finish();watch.exit();
 console.log(JSON.stringify({eager,files,milliseconds:performance.now()-start}));
}
