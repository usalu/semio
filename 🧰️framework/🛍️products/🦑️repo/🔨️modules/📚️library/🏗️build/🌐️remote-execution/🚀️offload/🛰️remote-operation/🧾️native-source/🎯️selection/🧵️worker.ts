import {parentPort,workerData,type MessagePort} from "node:worker_threads";
import {observedNativeSourceV1,selectedNativeSourceV1} from "./🟦️.ts";
import {observationPathsV1,observationVersion} from "./🟦️observation.ts";

const observation=workerData.observation as MessagePort|undefined;
if(observation){
 try{
  parentPort!.postMessage(await observedNativeSourceV1(workerData,async(_,paths)=>{
   const request={version:observationVersion,paths};
   if(!observationPathsV1(request))return undefined;
   return await new Promise(resolve=>{observation.once("message",resolve);observation.postMessage(request);});
  }));
 }finally{observation.close();}
}else parentPort!.postMessage(selectedNativeSourceV1(workerData));
