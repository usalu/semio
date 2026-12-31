/** 👶️ Stands for the root script around the exchange: it owns the early input and reaches the real dispatch, serves as the preparer when the front starts it again, and serves through the real gateway when the launch goes on. */
import {appendFileSync,existsSync} from "node:fs";
import {beginEarlyMcpInputV1} from "../../../🚪️gateway/⏳️early/🟦️.ts";
import {MCP_FRONT_POLICY_V1} from "../../🤝️protocol/🟦️.ts";

if(process.env[MCP_FRONT_POLICY_V1.environment]!==undefined)await import("../../🧪️tests/👶️preparer.ts");
else{
 const early=beginEarlyMcpInputV1(process.stdin),gate=process.env.MCP_EXCHANGE_GATE;
 appendFileSync(process.env.MCP_FRONT_TEST_LOG!,JSON.stringify({event:"launcher",pid:process.pid})+"\n");
 while(gate&&!existsSync(gate))await Bun.sleep(5);
 if(process.env.MCP_EXCHANGE_WITHOUT_EXECVE)(process as{execve?:unknown}).execve=undefined;
 const{dispatchPolicyArgv}=await import("../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
 if(!await dispatchPolicyArgv(process.argv.slice(2),import.meta.url)){
  appendFileSync(process.env.MCP_FRONT_TEST_LOG!,JSON.stringify({event:"goes-on",pid:process.pid,exchange:Object.keys(require.cache).some(path=>path.endsWith("🪶️front/🔀️exchange/🟦️.ts"))})+"\n");
  const{serveWarmMcpGateway}=await import("../../../🚪️gateway/🟦️.ts"),setup=JSON.parse(process.env.MCP_FRONT_TEST!) as{directory:string;command:string;args:string[]};
  const status=await serveWarmMcpGateway({stage:async()=>0,command:()=>setup.command,args:setup.args,cwd:setup.directory,env:{...process.env},input:process.stdin,output:process.stdout});
  process.stdout.write("",()=>process.exit(status));
 }
}
