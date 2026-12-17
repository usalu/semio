import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import {createScriptProcessEnvelope,readIssuedScriptProcessEnvelopeV1,receiveScriptProcessRequestInvocationV1,requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,scriptProcessEnvironment,scriptResourceProcessEnvironmentV1,SCRIPT_PROCESS_INVOCATION_ENV,withIssuedResourceControlV1,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import callerSchema from "../../../../🏗️build/🧬️schema/📥️caller.json";
import {rootDevProcessMatrixFreshCapabilitiesV1,rootDevProcessMatrixLaunchV1} from "../🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {withProcessMatrixRendererOriginalV1} from "./🟦️.ts";

test("renderer Original derives only from the actual issued matrix phase",async()=>{
 const root=process.cwd(),digest="a".repeat(64),argv=["dev","process-matrix","--source-cut="+digest],original=(await rootDevProcessMatrixFreshCapabilitiesV1(root,argv,{}))!,held={workspace:root,sourceRoot:root+"/source",overlay:root+"/overlay",digest},custody={};let active=true;
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("renderer.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withProcessMatrixRendererOriginalV1");if(!fn)throw Error("Renderer Original owner missing");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace("export async function","async function");
 const project=new Function("requireIssuedResourceControlInvocationV1","checkResourceLeaseControl","requireRetainedHubChildCustodyV1","readIssuedScriptProcessEnvelopeV1","readNativeCallerAuthorityV1","rootDevProcessMatrixLaunchV1","rootDevPlaygroundRequestV1","readOwnedBuildInvocationV1","validateJsonSchemaSubset","callerSchema","scriptInvocationEnvironment","SCRIPT_PROCESS_INVOCATION_ENV","scriptProcessEnvironment","scriptResourceProcessEnvironmentV1",code+";return withProcessMatrixRendererOriginalV1")(requireIssuedResourceControlInvocationV1,checkResourceLeaseControl,(value:unknown)=>{if(value!==custody||!active)throw Error("custody refused");return held;},readIssuedScriptProcessEnvelopeV1,readNativeCallerAuthorityV1,rootDevProcessMatrixLaunchV1,rootDevPlaygroundRequestV1,readOwnedBuildInvocationV1,validateJsonSchemaSubset,callerSchema,scriptInvocationEnvironment,SCRIPT_PROCESS_INVOCATION_ENV,scriptProcessEnvironment,scriptResourceProcessEnvironmentV1);
 const policy={version:1 as const,owner:"matrix-renderer-test",maximumElapsedMilliseconds:60000};
 const ambient={S_HUB_URL:process.env.S_HUB_URL,SEMIO_RETAINED_HUB_CHILD:process.env.SEMIO_RETAINED_HUB_CHILD,SEMIO_OWNED_JOINED_SERVE_NONCE_V1:process.env.SEMIO_OWNED_JOINED_SERVE_NONCE_V1};Object.assign(process.env,{S_HUB_URL:"http://untrusted",SEMIO_RETAINED_HUB_CHILD:"1",SEMIO_OWNED_JOINED_SERVE_NONCE_V1:"untrusted"});
 try{
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,original,Date.now()),async invocation=>withIssuedResourceControlV1(invocation,"matrix-renderer",30000,async control=>{
  await expect(withProcessMatrixRendererOriginalV1(invocation,control,{} as never,async()=>{})).rejects.toThrow();
  await project(invocation,control,custody,async({args,environment}:any)=>{
   expect(args).toEqual(["dev","playground","s","react","prototype","--serve-existing","--source-cut="+digest]);
   const envelope=JSON.parse(environment[SCRIPT_PROCESS_INVOCATION_ENV]);expect(new Ajv({strict:false}).validate(callerSchema,envelope.capabilities)).toBe(true);
   for(const name of Object.keys(ambient))expect(environment[name]).toBeUndefined();
   expect(envelope.capabilities.buildMode).toBe("prototype");expect(envelope.capabilities.native).toEqual(original.native);expect(envelope.capabilities.launches).toEqual([["repo",...args]]);expect(envelope.deadlineEpochMilliseconds).toBeLessThanOrEqual(Date.now()+30000);
   await receiveScriptProcessRequestInvocationV1(environment,async renderer=>{expect(readOwnedBuildInvocationV1(root,renderer,args).buildMode).toBe("prototype");expect(()=>readOwnedBuildInvocationV1(root,renderer,["dev","hub"])).toThrow();});
   expect(readIssuedScriptProcessEnvelopeV1(invocation).capabilities).toEqual(original);
  });
  held.digest="b".repeat(64);await expect(project(invocation,control,custody,async()=>{})).rejects.toThrow("Exact retained renderer source required");held.digest=digest;
  await expect(project(invocation,{} as never,custody,async()=>{})).rejects.toThrow();
  active=false;await expect(project(invocation,control,custody,async()=>{})).rejects.toThrow("custody refused");
 }));
 }finally{for(const [name,value] of Object.entries(ambient))if(value===undefined)delete process.env[name];else process.env[name]=value;}
});
