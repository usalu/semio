import{parentPort,workerData}from"node:worker_threads";
import{remoteClosureRecalledV1}from"./📼️record/🟦️.ts";

try{
 const recalled=remoteClosureRecalledV1(workerData.root,workerData.workspace,workerData.directory);
 parentPort!.postMessage({entries:recalled??(await import("./🟦️.ts")).remoteClosureEntriesOfV1(workerData.root,workerData.workspace,workerData.directory)});
}catch(error){parentPort!.postMessage({error:String((error as Error)?.message??error)});}
