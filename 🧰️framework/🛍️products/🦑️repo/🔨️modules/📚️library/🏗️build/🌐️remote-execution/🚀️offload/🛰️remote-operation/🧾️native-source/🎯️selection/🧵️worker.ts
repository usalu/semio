import {parentPort,workerData} from "node:worker_threads";
import {selectedNativeSourceV1} from "./🟦️.ts";
parentPort!.postMessage(selectedNativeSourceV1(workerData));
