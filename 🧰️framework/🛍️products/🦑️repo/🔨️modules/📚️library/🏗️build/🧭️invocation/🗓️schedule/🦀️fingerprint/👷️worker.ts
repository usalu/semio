import {parentPort,workerData} from "node:worker_threads";
import {cargoFingerprintV1} from "../🟦️.ts";
import type {CargoFingerprintInputV1} from "./🟦️.ts";

parentPort!.postMessage(cargoFingerprintV1(...workerData as CargoFingerprintInputV1));
