import {parentPort,workerData} from "node:worker_threads";
import {cargoFingerprintV1} from "../🟦️.ts";
import type {CargoFingerprintRequestV1} from "./🟦️.ts";

const request=workerData as CargoFingerprintRequestV1;
parentPort!.postMessage(await cargoFingerprintV1(...request.input));
