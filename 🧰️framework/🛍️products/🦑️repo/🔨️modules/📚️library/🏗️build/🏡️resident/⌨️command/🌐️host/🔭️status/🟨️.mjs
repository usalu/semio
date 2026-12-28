/** 🔭 Read-only host status without loading the graph implementation. */
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {processHolderAliveV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs";
import {HostUnavailableErrorV1,requestHostStatusV1} from "../../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {HOST_POLICY_V1,renderTextV1} from "../../../📨️protocol/🎚️policy/🟨️.mjs";

/** 🔎 Select the newest live descriptor for the same checkout and machine state. */
export function statusImplementationV1({identity,rows,alive}){
 return rows.filter(row=>row.identity?.root===identity.root&&row.identity?.state===identity.state&&/^[0-9a-f]{64}$/u.test(row.implementation)&&Number.isSafeInteger(row.pid)&&row.pid>1&&alive(row.pid,row.startMs)).sort((a,b)=>(Number(b.startedAt)||0)-(Number(a.startedAt)||0))[0]?.implementation;
}

/** 🖨️ Render the existing status contract for a requested implementation. */
export async function renderHostStatusV1({args,implementation,status,listed,print,say}){
   const found=await status(),json=args.includes("--output=json")||args.includes("--json");
   if(json&&found){print(JSON.stringify(found,null,2));return 0;}
   const others=listed().filter(row=>row.pid!==found?.pid);
   if(json){
    const otherServices=others.map(({pid,implementation,busy,stopping})=>({pid,implementation,busy:Number.isSafeInteger(busy)&&busy>=0?busy:0,stopping:stopping===true}));
    print(JSON.stringify({t:"host-unavailable",implementation,otherServices},null,2));
    return otherServices.length===0?1:0;
   }
   const mention=()=>{for(const row of others)print(say("host-other",{pid:row.pid,code:row.implementation.slice(0,12),state:say(row.stopping?"host-other-stopping":row.busy>0?"host-other-busy":"host-other-idle",{busy:row.busy})}));};
   if(!found){if(others.length===0){print(say("host-down",{}));return 1;}mention();return 0;}
   print(say("host-started",{pid:found.pid,workspaces:found.workspaces.length,megabytes:found.rssMb}));mention();
   if(found.identity)print(say("host-identity",{code:found.identity.implementation.slice(0,12),root:found.identity.root,state:found.identity.state||"(checkout)",started:new Date(found.startedAt).toISOString(),inFlight:found.inFlight,queued:found.queue,endpoint:found.identity.endpoint,log:found.identity.log}));
   if(found.owner)print(say("host-owner-"+found.owner.route,{pid:found.owner.pid,seconds:found.owner.idleSeconds}));
   if(found.memory)print(say("host-memory",{rss:found.memory.rssMb,hwm:found.memory.hwmMb??"?",heap:found.memory.heapMb,objects:found.memory.objectCount,caches:found.memory.caches.length}));
   if(found.plans)print(say("host-plans",{total:found.plans.total,hits:found.plans.hits,computed:found.plans.computed,seconds:Math.round(found.plans.lastMilliseconds/1000),budget:found.plans.budgetRefusals,reinferred:found.plans.load?.ownersReinferred??"?",cutoff:found.plans.load?.ownersCutOff??"?",files:found.plans.captureFiles,probes:found.plans.captureProbes}));
   if(found.reload&&found.reload.state!=="current")print(say("host-reload-"+found.reload.state,{next:String(found.reload.next??"").slice(0,12),seconds:Math.round((found.reload.state==="draining"?HOST_POLICY_V1.reload.drainStallMilliseconds:HOST_POLICY_V1.reload.maximumDeferralMilliseconds)/1000),reason:found.reload.reason??""}));
   return 0;
}

/** 📊 Observe a live generation without capturing the current source graph. */
export async function runReadOnlyHostStatusV1({root,args,languages,environment=process.env,platform=process.platform,stdout=/** @type {{write(text:string):unknown}} */(process.stdout),stderr=process.stderr,signal}){
 const runtime=hostEndpointsV1("0".repeat(64),environment,platform,undefined,root,null),rows=[];
 try{for(const name of readdirSync(runtime.directory)){
  if(!/^host-[0-9a-f]{12}\.json$/u.test(name))continue;
  try{const row=JSON.parse(readFileSync(join(runtime.directory,name),"utf8"));const endpoint=hostEndpointsV1(row.implementation,environment,platform,undefined,root,row.identity?.execution??null);if(name==="host-"+endpoint.tag+".json"&&row.identity?.implementation===row.implementation&&row.endpoint===endpoint.endpoint)rows.push(row);}catch{}
 }}catch{}
 const alive=(pid,startMs)=>processHolderAliveV1({pid,startMs:Number.isSafeInteger(startMs)&&startMs>0?startMs:0});
 const selected=rows.filter(row=>row.identity?.root===runtime.identity.root&&row.identity?.state===runtime.identity.state&&alive(row.pid,row.startMs)).sort((a,b)=>(Number(b.startedAt)||0)-(Number(a.startedAt)||0))[0],implementation=selected?.implementation??"0".repeat(64);
 const listed=()=>rows.filter(row=>row.identity?.root===runtime.identity.root&&row.identity?.state===runtime.identity.state&&alive(row.pid,row.startMs));
 const say=(key,fields)=>{const text=renderTextV1(key,fields,languages);return text?Object.values(text).join("\n"):key;};
 const print=text=>stdout.write(text+"\n");
 const status=async()=>{if(!selected)return undefined;const found=await requestHostStatusV1({implementation,environment,platform,signal,root,execution:selected.identity?.execution??null});return found?.pid===selected.pid&&found.identity?.implementation===implementation&&found.identity?.root===runtime.identity.root&&found.identity?.state===runtime.identity.state&&found.identity?.execution===selected.identity?.execution?found:undefined;};
 try{return await renderHostStatusV1({args,implementation,status,listed,print,say});}catch(error){if(!(error instanceof HostUnavailableErrorV1)||error.reason!=="timeout")throw error;stderr.write(say("host-status-timeout",{})+"\n");return 1;}
}
