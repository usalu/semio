import {withOwnedCommandChannelV1,streamOwnedCommandChannelV1,finishOwnedCommandChannelInputV1,readOwnedCommandChannelTerminalV1} from "@semio-tech/process/execution";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {createCadRootCompletionCounterV1,createSignedOriginalCompletionCounterV1} from "../🧾️completion/🟦️.ts";

/** 📥️ Keeps bounded diagnostic tails and counts every complete stdout marker. */
export async function captureHubTestOutputV1(command:string,args:readonly string[],cwd:string,control:ResourceLeaseControl,env:Readonly<Record<string,string|undefined>>,output:Readonly<{maximumBytes:number;maximumLines:number}>):Promise<Readonly<{stdout:string;stderr:string;completionCount:number;signedCompletionCount:number}>>{
 const tailLimit=Math.max(1,Math.min(65536,Math.floor((output.maximumBytes-256)/8)));
 if(output.maximumBytes<264||output.maximumLines<4)throw Error("Bounded Hub test output required");
 const lineLimit=Math.floor((output.maximumLines-4)/2),counter=createCadRootCompletionCounterV1(),signedCounter=createSignedOriginalCompletionCounterV1(),streams={stdout:{text:"",dropped:0},stderr:{text:"",dropped:0}};
 const sink=(stream:"stdout"|"stderr")=>({write(text:string,done:(error?:Error|null)=>void){try{if(stream==="stdout"){counter.write(text);signedCounter.write(text);}const row=streams[stream];row.text+=text;if(row.text.length>tailLimit){row.dropped+=row.text.length-tailLimit;row.text=row.text.slice(-tailLimit);}let lines=0;for(let i=row.text.length-1;i>=0;i--)if(row.text[i]==="\n"&&++lines>lineLimit){row.dropped+=i+1;row.text=row.text.slice(i+1);break;}done();}catch(error){done(error instanceof Error?error:Error(String(error)));}}});
 const result=await withOwnedCommandChannelV1(command,args,cwd,{control,env,output},async channel=>{await streamOwnedCommandChannelV1(channel,{stdout:sink("stdout"),stderr:sink("stderr"),streamInput:true});await finishOwnedCommandChannelInputV1(channel);return readOwnedCommandChannelTerminalV1(channel);});
 const render=(row:{text:string;dropped:number})=>(row.dropped?`[… ${row.dropped} diagnostic characters elided …]\n`:"")+row.text;
 const stdout=render(streams.stdout),stderr=render(streams.stderr),completionCount=counter.finish(),signedCompletionCount=signedCounter.finish();
 if(result.value.status!==0||result.value.signal!==null)throw Error(`Hub test failed: status ${result.value.status}, signal ${result.value.signal}\n${stdout}\n${stderr}`);
 return Object.freeze({stdout,stderr,completionCount,signedCompletionCount});
}
