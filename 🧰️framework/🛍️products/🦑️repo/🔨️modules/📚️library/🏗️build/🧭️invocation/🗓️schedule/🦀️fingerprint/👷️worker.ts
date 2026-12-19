import {parentPort,workerData} from "node:worker_threads";
import {cargoFingerprintV1,planScheduledCargoV1} from "../🟦️.ts";
import type {CargoFingerprintRequestV1} from "./🟦️.ts";

const request=workerData as CargoFingerprintRequestV1;
parentPort!.postMessage(request.kind==="plan"?await planScheduledCargoV1(...request.input,request.graph):await cargoFingerprintV1(...request.input));
