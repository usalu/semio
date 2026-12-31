/** 👶️ Stands for today's way without the light front: the ordinary gateway under the real root capacity frame, the client's input read before the frame as the root script does, the booking already given back, and a server start asked for from an event of that input. */
import {createMcpServingCapacityV1} from "../serving.ts";
import {serveWarmMcpGateway} from "../../🚪️gateway/🟦️.ts";
import {beginEarlyMcpInputV1} from "../../🚪️gateway/⏳️early/🟦️.ts";
import * as routing from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {join} from "node:path";

beginEarlyMcpInputV1(process.stdin);
const say=(line:string)=>void process.stderr.write(line+"\n");
const port={serve:async()=>{say("serve");return true;},rebuild:async()=>{say("rebuild");return true;}};
const envelope=routing.createScriptProcessEnvelope({version:1,owner:"fixture:serving-gateway",maximumElapsedMilliseconds:0},{},Date.now());
let status=1;
await routing.withScriptProcessEnvelope(envelope,async original=>{
 await routing.withScriptInvocationCapacityV1(original,{},async()=>{
  const owner=createMcpServingCapacityV1(routing.scriptInvocationServiceCapacityV1(original));
  owner.standby();
  await new Promise(done=>setTimeout(done,10));
  status=await serveWarmMcpGateway({
   stage:(_progress,_signal,serving)=>new Promise<number>(done=>void process.stdin.once("data",()=>{serving();done(0);})),
   command:signal=>owner.begin(signal).then(end=>{end();return process.execPath;}),
   args:[join(import.meta.dir,"../../🪶️front/🧪️tests/👶️server.ts")],cwd:import.meta.dir,env:{...process.env},input:process.stdin,output:process.stdout,
  });
  await owner.close();
 },undefined,port);
});
process.stdout.write("",()=>process.exit(status));
