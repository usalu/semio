import {parentPort,workerData} from "node:worker_threads";
import {createFleetMetricsCollectorV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🛰️collector/🟦️.ts";
import {fleetMetricsSourcesV1} from "../🟦️.ts";

/** 🧵️ The thread of the metrics collector of one machine: it steps the collector on its own timer and publishes the rings to the store, so the synchronous reads and writes on the network volume stall this thread and never the event loop of the readiness service. It reports lines to the parent and, on `stop`, closes the collector (the last window is published) and ends.
 * @see ../🟦️.ts */
const input=workerData as {directory:string;root:string;environment:Record<string,string|undefined>;origin:string;store?:string;tickMilliseconds:number};
const collector=createFleetMetricsCollectorV1({directory:input.directory,checkout:input.root,sources:fleetMetricsSourcesV1({root:input.root,environment:input.environment,origin:input.origin}),report:line=>{parentPort?.postMessage({line});},...input.store===undefined?{}:{store:{root:input.store,origin:input.origin}}});
const step=():void=>{try{collector.step();}catch{}};
step();
const timer=setInterval(step,input.tickMilliseconds);
parentPort?.on("message",message=>{if(message!=="stop")return;clearInterval(timer);try{collector.close();}catch{}parentPort?.postMessage({stopped:true});process.exit(0);});
