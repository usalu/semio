import {parentPort,workerData} from "node:worker_threads";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import fixture from "./🧫️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";
const input=workerData;
if(input.file==="error")throw refuseBuildV1("failed","remote-execution.worker-failure");
if(input.file==="invalid")parentPort!.postMessage({version:1,digest:"invalid"});
else if(input.file.startsWith("observe-")){
 const vector=fixture.observations.find(row=>input.file==="observe-"+row.id)!;
 const observation=input.observation;
 observation.once("message",(files:readonly ({sha256:string}|null)[]|undefined)=>{
  observation.close();
  parentPort!.postMessage({version:1,algorithm:"sha256-path-content-v1",digest:files?.[0]?.sha256??"a".repeat(64),files:1});
 });
 observation.postMessage({version:1,paths:vector.paths});
}
else{const until=Date.now()+180;while(Date.now()<until){}const digest=createHash("sha256").update(readFileSync(input.manifest)).digest("hex");parentPort!.postMessage({version:1,algorithm:"sha256-path-content-v1",digest,files:1});}
