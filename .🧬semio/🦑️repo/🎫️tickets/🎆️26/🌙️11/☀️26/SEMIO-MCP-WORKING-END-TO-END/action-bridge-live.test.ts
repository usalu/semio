import { test, expect } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { mkdtempSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { createDefaultShellState, useAgentBridge } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🟦️.tsx";
import { createAgentArtifactRouteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🟦️.ts";

test("native MCP invokes a spawned auxiliary window through the production React route", async () => {
 const ticket=resolve(import.meta.dirname), checkout=resolve(ticket,"../../../../../../.."), workspace=mkdtempSync(join(ticket,"🗑️generated","action-bridge-"));
 const config=JSON.parse(readFileSync(join(checkout,".mcp.json"),"utf8")).mcpServers.semio, catalog=resolve(checkout,config.args[config.args.indexOf("--catalog")+1]), policy=config.args[config.args.indexOf("--operation-policy")+1];
 const client=new Client({name:"action-bridge",version:"1.0"});
 const transport=new StdioClientTransport({command:process.env.SEMIO_CENSUS_NATIVE_BINARY!,cwd:checkout,args:["stdio","--folder",workspace,"--scopes","workspace.read,artifact.write,ui.observe,ui.control","--operation-policy",policy,"--host-driver-policy",join(policy,"..","🏛️host-driver-policy.json")],env:{...process.env,SEMIO_PLUGIN_CATALOG:catalog,S_AGENT_BRIDGE_DIR:workspace},stderr:"pipe"});
 try {
  await client.connect(transport);
  const app=JSON.parse(readFileSync(join(checkout,"🌎️hub/🧩️compositions/🗒️note/🧩️component/🔣️.json"),"utf8")).manifest.apps[0];
  const capability=`note.${app.id}.cmd.setGridVisible`, targetWindow="note-a::aux", actions:any[]=[];
  const definition=await client.readResource({uri:`semio://capability/${capability}`});
  expect(JSON.stringify(definition)).toContain(capability);
  const ports={agentDeferredPlansRef:{current:new Map()},sessionRef:{current:{pluginId:"host",instanceId:1,app:{id:"host",controllerId:"host",windowKinds:[{id:"host"}]}}},spawnedAppsRef:{current:[{id:"note-a",pluginId:"note",appId:app.id,instanceId:2}]},loadedPluginsRef:{current:[{manifest:{apps:[app],commands:[]},handle:{pluginId:"note",readHistory:async()=>({cursor:1,upserts:[{seq:1,actionId:"edit-1"}]})}}]},onActionRef:{current:async(action:any)=>{actions.push(action);return {kind:"applied",inputSeq:1,output:{confirmed:"window-action"}}}},activeWindowIdRef:{current:"host"},ownsWindow:(instance:string,plugin:string,window:string)=>instance==="2"&&plugin==="note"&&window===targetWindow};
  const route=createAgentArtifactRouteV1(ports as never);
  const offers=join(workspace,"offers"); await waitFor(()=>expect(readdirSync(offers)).toHaveLength(1),{timeout:10000});
  const offer=JSON.parse(readFileSync(join(offers,readdirSync(offers)[0]),"utf8"));
  const hook=renderHook(()=>useAgentBridge({config:offer,initialState:{...createDefaultShellState(),activeWindowId:"host"},instances:[{pluginId:"note",appId:app.id,instanceId:"2",artifactRef:"document-a",windowIds:[targetWindow]}],onAppCommand:route}));
  try {
   await waitFor(()=>expect(hook.result.current.status).toBe("open"),{timeout:8000});
   const target={pluginId:"note",appId:app.id,instanceId:"2",artifactRef:"document-a",windowId:targetWindow};
   const conflicting=await client.callTool({name:"action_prepare",arguments:{capabilityId:capability,input:{},target,context:{locale:"en",terminology:"native",windowId:"host"}}});
   expect(conflicting.isError).toBe(true);
   expect(conflicting.structuredContent).toMatchObject({code:"INPUT_INVALID"});
   const prepared=await client.callTool({name:"action_prepare",arguments:{capabilityId:capability,input:{},target,...(process.env.SEMIO_PROBE_CONTEXT ? { context: { locale: "en", terminology: "native", windowId: targetWindow } } : {})}});
   expect(prepared.isError,JSON.stringify(prepared)).not.toBe(true);
   const handle=(prepared.structuredContent as any).preparedHandle;
   expect(handle).toBeTruthy();
   const invoked=await client.callTool({name:"action_invoke",arguments:{preparedActionHandle:handle}});
   expect(invoked.isError,JSON.stringify(invoked)).not.toBe(true);
   expect(invoked.structuredContent).toMatchObject({status:"SUCCEEDED"});
   expect(JSON.stringify(invoked.structuredContent)).toContain("window-action");
   expect(actions).toHaveLength(1);
   expect(actions[0].provenance.windowId).toBe(targetWindow);
   expect(hook.result.current.shellState.activeWindowId).toBe("host");
  } finally {hook.unmount()}
 } finally {await client.close()}
},45000);
