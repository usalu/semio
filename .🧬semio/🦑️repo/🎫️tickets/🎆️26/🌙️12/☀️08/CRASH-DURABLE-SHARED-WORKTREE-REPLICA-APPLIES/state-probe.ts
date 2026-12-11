import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const paths=localPathsV1("C:/semio"),tables=tablesV1();
const local=await loadLocal(paths,tables,"read");
const {files,queue,manifest,book}=tables;
let live=0,puts=0,dels=0;for(const id of files.ids()){if(files.live(id)){live++;if(files.operationAt(id)==="put")puts++;else if(files.operationAt(id)==="delete")dels++;}}
console.log(JSON.stringify({source:local.source,mixed:local.mixed,filesSize:files.size,live,puts,dels,queue:queue.size,manifest:manifest.ids().length,cursors:Object.keys(local.cursors).length,logSize:local.log.size,good:local.log.good}));
for(const p of process.argv.slice(2)){const id=book.find(p);console.log(p.slice(-60),id===undefined?"no-id":{live:files.live(id),op:files.operationAt(id),hlc:files.hlcAt(id),queued:queue.hasId(id),manifestOp:manifest.operationAt(id)});}
