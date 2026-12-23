import {proveSealedLiveExactV1} from "../../🛫️run/🟦️.ts";
import {createImplementationFlightV1} from "../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🛫️flight/🟦️.ts";

/** 🧫️ The entry the sealed proof test captures and starts through the snapshot loader: it answers the promotion's load check as a kernel does, and asked with `probe <root> <door> <kernel>` it runs the real runner and the real flight from the Source it was loaded with, with a promotion that only says it was asked. */
export async function runCapturedBuildSourceV1(args:readonly string[],source:Readonly<{loaderSha256?:string}>):Promise<void>{
 if(args.some(value=>value.startsWith("--semio-implementation-check="))){process.stdout.write(JSON.stringify({check:"loaded",role:"kernel",matches:true,loaderSha256:source.loaderSha256})+"\n");return;}
 const [verb,root,door,kernel]=args.slice(-4);
 if(verb!=="probe")return;
 let proof:unknown,promoted=false;
 const flight=createImplementationFlightV1({now:Date.now,
  async prove(signal){const answer=await proveSealedLiveExactV1({root:root!,environment:{},entries:{door:door!,kernels:[kernel!]},milliseconds:30000,signal});proof=answer;return answer;},
  async promote(){promoted=true;return{ready:true,detail:""};}});
 const answer=await flight.promote("probe",new AbortController().signal);
 process.stdout.write(JSON.stringify({proof,promoted,ready:answer.ready})+"\n");
}
