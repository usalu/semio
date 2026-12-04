import {parentPort,workerData} from "node:worker_threads";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
const input=workerData;
if(input.file==="error")throw Error("worker failure");
if(input.file==="invalid")parentPort!.postMessage({version:1,digest:"invalid"});
else{const until=Date.now()+180;while(Date.now()<until){}const digest=createHash("sha256").update(readFileSync(input.manifest)).digest("hex");parentPort!.postMessage({version:1,algorithm:"sha256-path-content-v1",digest,files:1});}
