/** 🛤️ The two launches of `servePublishedMcpStdioV1` for the tests that evaluate its source: today's gateway, and the preparer the front starts. Each gets only its own serving side; the other one fails the test. */
import {createLeaseCustodyV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {MCP_FRONT_POLICY_V1,readMcpModelHeadStampV1} from "../🤝️protocol/🟦️.ts";

export const mcpLaunchPathsV1=["gateway","preparer"] as const;
export type McpLaunchPathV1=(typeof mcpLaunchPathsV1)[number];
type Ports=Record<string,unknown>;

/** 🧫️ Builds the function under test from `ports` (their `serveWarmMcpGateway` stands for whichever side serves) and, for the preparer, marks its environment argument as the front does. */
export function mcpLaunchV1<T extends (...args:any[])=>unknown>(path:McpLaunchPathV1,ports:Ports,build:(ports:Ports)=>T):T{
 const wrong=(name:string)=>():never=>{throw Error(`The ${path} launch reached ${name}`);},serve=ports.serveWarmMcpGateway,preparer=path==="preparer";
 const actual=build({mcpHandoverProgramV1:wrong("mcpHandoverProgramV1"),...ports,MCP_FRONT_POLICY_V1,readMcpModelHeadStampV1,
  createLeaseCustodyV1:preparer?createLeaseCustodyV1:wrong("createLeaseCustodyV1"),serveWarmMcpGateway:preparer?wrong("serveWarmMcpGateway"):serve,serveMcpPreparerV1:preparer?serve:wrong("serveMcpPreparerV1")});
 if(!preparer)return actual;
 return ((...args:any[])=>{while(args.length<5)args.push(undefined);args[4]={...args[4]??process.env,[MCP_FRONT_POLICY_V1.environment]:"1",[MCP_FRONT_POLICY_V1.switch.environment]:MCP_FRONT_POLICY_V1.switch.value};return actual(...args);}) as T;
}
