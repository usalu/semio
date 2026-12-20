import {parentPort,workerData} from "node:worker_threads";
import {cargoFingerprintV1} from "./📥️source.ts";
import type {CargoFingerprintRequestV1} from "./🟦️.ts";

const request=workerData as CargoFingerprintRequestV1;
if(request.kind==="plan"){
 const {planScheduledCargoV1}=await import("../🟦️.ts");
 parentPort!.postMessage(await planScheduledCargoV1(...request.input,request.graph));
}else parentPort!.postMessage(await cargoFingerprintV1(...request.input));
