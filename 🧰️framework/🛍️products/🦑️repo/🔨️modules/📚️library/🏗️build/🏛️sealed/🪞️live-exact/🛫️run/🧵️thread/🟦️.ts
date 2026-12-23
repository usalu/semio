import {parentPort,workerData} from "node:worker_threads";
import {sealedLiveExactV1,type SealedLiveExactInputV1} from "../../🟦️.ts";

parentPort!.postMessage(sealedLiveExactV1(workerData as SealedLiveExactInputV1));
