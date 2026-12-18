import {expect,mock,test} from "bun:test";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️selection.json";

const root=process.cwd(),catalogRoot=resolve(root,"catalog"),handle={},invocation={},controller=new AbortController(),control={signal:controller.signal};
let live=true,changed=false,role="plugin",packageId=fixture.packageId,calls=0;
mock.module(fileURLToPath(new URL("../../../🏗️staging/mcp-checkout.ts",import.meta.url)),()=>({withHeldMcpCheckoutV1:async()=>{throw Error("mock checkout cannot issue custody");},requireHeldMcpCheckoutV1:(h:unknown,i:unknown,c:unknown)=>{if(!live||h!==handle||i!==invocation||c!==control||controller.signal.aborted)throw Error("expired custody");return {sourceRoot:root,sourceDigest:fixture.digest,mode:"release"};}}));
mock.module(fileURLToPath(new URL("../../🛡️publisher/🟦️.ts",import.meta.url)),()=>({inspectMcpPublisherV1:async (_root:string,_catalog:string,_missing:unknown,_signal:AbortSignal,expected?:unknown)=>{calls++;if(changed&&expected)throw Error("catalog changed");return {...fixture,root,catalogRoot,role,packageId};}}));
const {resolveHeldMcpModelRequestV1}=await import("./🛂️selection.ts");
const select=()=>resolveHeldMcpModelRequestV1(handle as never,invocation as never,control as never,catalogRoot,fixture);

test("held model selection checks publisher, target and renewed custody",async()=>{
 const result=await select();
 expect(result.request).toMatchObject({sourceDigest:fixture.digest,catalogDigest:fixture.digest,pluginId:fixture.pluginId,packageName:fixture.packageName,mode:"release",target:`${fixture.packageName}:component-model:release`});
 expect(result.args.slice(1)).toEqual(["component","--manifest",fixture.cratePath+"/Cargo.toml","--facet","model"]);
 expect(calls).toBe(2);
 role="extension";await expect(select()).rejects.toThrow("Manifest differs");role="plugin";
 packageId="semio:other";await expect(select()).rejects.toThrow("Manifest differs");packageId=fixture.packageId;
 changed=true;await expect(select()).rejects.toThrow("catalog changed");changed=false;
 live=false;await expect(select()).rejects.toThrow("expired custody");live=true;
 await expect(resolveHeldMcpModelRequestV1(handle as never,invocation as never,control as never,resolve(root,"../foreign"),fixture)).rejects.toThrow("Cut-local catalog");
 controller.abort();await expect(select()).rejects.toThrow("expired custody");
});
