import {statSync} from "node:fs";
import {join,resolve} from "node:path";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";

const root=resolve(process.argv[2]!),paths=localPathsV1(root),tables=tablesV1(),before=process.memoryUsage().rss,started=performance.now();
const local=await loadLocal(paths,tables);
const seconds=(performance.now()-started)/1000,size=(file:string)=>{try{return statSync(file).size;}catch{return 0;}};
console.log(JSON.stringify({seconds,rssBeforeMegabytes:before/1048576,rssAfterMegabytes:process.memoryUsage().rss/1048576,source:local.source,checkpointBytes:local.checkpointBytes,walBytes:size(paths.wal),files:tables.files.size,queue:tables.queue.size,origins:Object.keys(local.cursors).length}));
