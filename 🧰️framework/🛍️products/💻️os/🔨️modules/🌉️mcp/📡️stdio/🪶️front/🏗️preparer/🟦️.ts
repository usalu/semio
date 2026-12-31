/** 🏗️ Hosts the preparing side of the stdio launch: the same launch a gateway would serve, driven over JSON lines by the light front, which owns the client and the native server. */
import {createInterface} from "node:readline";
import {handoffEarlyMcpInputV1} from "../../🚪️gateway/⏳️early/🟦️.ts";
import {describeMcpFailureV1,type WarmMcpLaunch} from "../../🚪️gateway/🟦️.ts";
import {claimMcpResourceV1,readMcpFrontMessageV1,MCP_FRONT_POLICY_V1,type McpClaimV1,type McpPreparerMessageV1,type McpPublicationFactsV1} from "../🤝️protocol/🟦️.ts";
import capacityProtocol from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import orderProtocol from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🧬️schema/🔣️.json" with {type:"json"};

/** 🧳️ A launch that can also name the claims of its admissions and the facts of its publication. */
export type McpPreparationV1=Omit<WarmMcpLaunch,"stage">&Readonly<{stage:(log:(line:string)=>void,signal:AbortSignal,serving:()=>void,admitOnly?:boolean)=>Promise<number>;claims:()=>readonly McpClaimV1[];facts:(command:string,token:unknown)=>McpPublicationFactsV1}>;

/** 🧼️ The server outlives this process, so it gets none of its grant, lease or role variables. */
function serverEnvironment(environment:NodeJS.ProcessEnv):Record<string,string>{
 const {grantEnvironment,planEnvironment,marksEnvironment,handoverEnvironment}=capacityProtocol.definitions.Protocol.const;
 const own=new Set<string>([grantEnvironment,planEnvironment,marksEnvironment,handoverEnvironment,orderProtocol.definitions.Protocol.const.inheritedEnvironment,MCP_FRONT_POLICY_V1.environment]);
 return Object.fromEntries(Object.entries(environment).filter((entry):entry is [string,string]=>entry[1]!==undefined&&!own.has(entry[0])));
}

/** 🛰️ Prepares on request and hands every prepared server over (with the `admitOnly` value in its environment it only admits what is published and builds nothing but the models it is asked for): each handover keeps its own shared claims until the front confirms that it holds them. Ends with the front's `retire` or the end of its input. */
export function serveMcpPreparerV1(launch:McpPreparationV1):Promise<number>{
 return new Promise(resolve=>{
  const stopped=new AbortController(),held=new Map<number,()=>void>(),signals=["SIGINT","SIGTERM","SIGHUP"] as const;
  let tail=Promise.resolve(),sequence=0,ended=false,prepared:Promise<number>|undefined,models=Promise.resolve();
  const send=(message:McpPreparerMessageV1):void=>{if(!ended)launch.output.write(JSON.stringify(message)+"\n");};
  const progress=(line:string):void=>send({type:"progress",line});
  const publish=(type:"usable"|"ready"):Promise<void>=>{
   const claims=launch.claims();
   return tail=tail.then(async()=>{
    if(ended)return;
    const holds=await Promise.all(claims.map(claim=>claimMcpResourceV1(claim,stopped.signal)));
    const admission=new AbortController(),command=await launch.command(admission.signal),token=launch.onChildBegin?.(command,admission.signal),id=++sequence;
    held.set(id,()=>{for(const hold of holds)hold.release();void launch.onChildSettled?.(token);});
    send({type,id,payload:{command,args:launch.args,cwd:launch.cwd,environment:serverEnvironment(launch.env),claims,...launch.facts(command,token)}});
   }).catch(error=>{if(!ended)progress(`[semio-os-mcp] ${describeMcpFailureV1(error)}`);});
  };
  const confirm=(id:number):void=>{held.get(id)?.();held.delete(id);};
  const admitOnly=process.env[MCP_FRONT_POLICY_V1.environment]===MCP_FRONT_POLICY_V1.admitOnly;
  const prepare=():Promise<number>=>prepared??=launch.stage(progress,stopped.signal,()=>void publish("usable"),admitOnly).then(async status=>{
   await tail;
   if(status===0)await publish("ready");else send({type:"failed",request:"prepare",status,message:`staging exited with status ${status}`});
   return status;
  },error=>{send({type:"failed",request:"prepare",status:1,message:describeMcpFailureV1(error)});return 1;});
  const model=(pluginId:string,cratePath:string):void=>{
   const built=prepare();
   models=models.then(async()=>{
    await built;
    if(!launch.models)throw Error("No component model builder");
    if(await launch.models({pluginId,cratePath},progress,stopped.signal))await publish("ready");
    send({type:"modelled",pluginId});
   }).catch(error=>send({type:"failed",request:"model",status:1,message:describeMcpFailureV1(error),pluginId}));
  };
  const stop=(code:number):void=>{
   if(ended)return;
   ended=true;stopped.abort(Error("MCP client input ended"));
   for(const signal of signals)process.off(signal,interrupt);
   launch.onStop?.();
   for(const id of [...held.keys()])confirm(id);
   client.close();
   resolve(code);
  };
  const interrupt=():void=>stop(143);
  for(const signal of signals)process.once(signal,interrupt);
  handoffEarlyMcpInputV1(launch.input);
  const client=createInterface({input:launch.input});
  client.on("line",line=>{
   const message=readMcpFrontMessageV1(line);
   if(!message)return;
   if(message.type==="prepare")void prepare();
   else if(message.type==="model")model(message.pluginId,message.cratePath);
   else if(message.type==="held")confirm(message.id);
   else stop(0);
  }).on("close",()=>stop(0));
  void launch.expected?.then(expected=>{if(!expected)send({type:"expected",value:false});});
 });
}
