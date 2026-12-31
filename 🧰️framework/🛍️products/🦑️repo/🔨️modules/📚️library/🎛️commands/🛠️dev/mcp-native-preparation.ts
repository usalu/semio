import {resolve} from "node:path";
import {readBuildMode} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,scriptInvocationEnvironment,withContainedScriptInvocationV1,withContainedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {HeldMcpCheckoutV1} from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/mcp-checkout.ts";

/** 🏗️ Retains the shared issued producer, source identity and native staging custody. */
export async function createMcpNativePreparationV1(workspace:string,invocation:ScriptInvocation,control:ReturnType<typeof createIssuedResourceControlV1>,mode:ReturnType<typeof readBuildMode>){
 const {buildMcpArtifactV1,requireHeldMcpCheckoutV1,MCP_MANIFEST_REL}=await import("../../../../../💻️os/🔨️modules/🌉️mcp/📦️packages/🟦️typescript/🟦️.ts");
      const [{ ensureRootDependenciesV1 }, { rootCommandRegistryV1 }] = await Promise.all([import("../🗂️registry/🥾️provision/🟦️.ts"), import("../🗂️registry/🟦️.ts")]);
      const { withMcpBuildCapacityV1, withMcpStagingPrerequisiteV1, mcpStagingAdmissionKeyV1 } = await import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts");
      const withPrerequisite = <T>(signal: AbortSignal, stage: () => Promise<T>) => withMcpStagingPrerequisiteV1(process.env, signal,
        (environment, active) => ensureRootDependenciesV1(workspace, rootCommandRegistryV1(), "dev", active, environment), stage);
      const prepareCompiler=async(active:AbortSignal):Promise<void>=>{
        if(process.platform==="darwin"){
          const prepared=await withContainedScriptInvocationV1(invocation,async inner=>{
            const control=scriptCompilerAdmissionControlV1(inner,"dev:mcp:compiler-substrate",0,active);
            const [{requireDarwinRustBirthAuthorityV1},{provisionDarwinCompilerSubstrateV1}]=await Promise.all([
              import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎟️authority.ts"),
              import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts"),
            ]);
            const root=requireDarwinRustBirthAuthorityV1(inner,control);
            if(resolve(root)!==resolve(workspace))throw Error("Exact MCP compiler substrate checkout required");
            const {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1}=await import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts");
            const {runMcpCompilerBirthV1}=await import("./mcp-compiler-birth.ts");
            await runMcpCompilerBirthV1(control.signal,()=>repositoryFundedDarwinCompilerPresentV1(repositoryFundedDarwinCompilerPlacementV1(root)),async()=>{
              const {gateConsentBlockedV1,refuseConsentBlockedV1}=await import("../../🏗️build/🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs");
              const gated=await gateConsentBlockedV1(root,{door:"cli",commandTree:true,environment:process.env});
              if(gated.fault!==undefined)throw refuseConsentBlockedV1(gated.fault);
            },()=>provisionDarwinCompilerSubstrateV1(inner,control));
          });
          if(prepared.status==="failed")throw prepared.error;
          active.throwIfAborted();
        }
        active.throwIfAborted();
      };
 const stageNative=async(target:string,progress:(line:string)=>void,signal:AbortSignal,checkout?:HeldMcpCheckoutV1):Promise<number>=>{
          if(checkout){
            const phase=createRequestedIssuedResourceControlV1(control,0,signal),cut=requireHeldMcpCheckoutV1(checkout,invocation,phase);
            await withMcpBuildCapacityV1(`mcp staging ${target}`,signal,progress,async()=>{
              const built=await withContainedIssuedResourceControlV1(phase,attempt=>buildMcpArtifactV1(workspace,invocation,attempt,progress,{checkout}));
              if(built.status==="failed")throw built.error;
            },{exclusiveKey:mcpStagingAdmissionKeyV1(resolve(cut.sourceRoot,MCP_MANIFEST_REL),mode),invocation});
            return 0;
          }
          const [{createMcpFinishedPreparationV1,publishedMcpDigestV1},{mcpPreparationKeyV1,runMcpPreparationFlightV1},{mcpPreparationEnvironmentV1,mcpPreparationIdentityV1},{runScheduledInvocationV1},{admittedMcpIdentityV1,boundedMcpIdentityV1,mcpIdentityBudgetV1}] = await Promise.all([
            import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧠️finished/🟦️.ts"),
            import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/flight.ts"),
            import("./mcp-identity.ts"),
            import("../../🏗️build/🧭️invocation/🗓️schedule/🟦️.ts"),
            import("./mcp-identity-timeout.ts"),
          ]);
          const manifest=resolve(workspace,MCP_MANIFEST_REL), identityEnvironment=mcpPreparationEnvironmentV1(process.env);
          const finished=createMcpFinishedPreparationV1(workspace,manifest,mode,()=>publishedMcpDigestV1(workspace,mode,invocation,createRequestedIssuedResourceControlV1(control,0,signal)),progress);
          const probeKey=identityEnvironment===undefined?undefined:mcpPreparationKeyV1(resolve(workspace),manifest,mode,"source-probe",process.execPath,identityEnvironment);
          const identity=async():Promise<string|undefined>=>{
            if(probeKey===undefined)return undefined;
            const maximum=mcpIdentityBudgetV1.admissionMilliseconds+mcpIdentityBudgetV1.computeMilliseconds;
            return boundedMcpIdentityV1(signal,maximum,async deadline=>{
              const result=await runScheduledInvocationV1({args:["mcp-source-identity",manifest,mode],fingerprint:probeKey,workspace:workspace,environment:{...process.env},write:progress,signal:deadline,
                work:async context=>{
                  const active=AbortSignal.any([deadline,context.signal]);
                  const value=await admittedMcpIdentityV1(active,mcpIdentityBudgetV1,
                    (queued,body)=>withMcpBuildCapacityV1("mcp source identity",queued,progress,body,{exclusiveKey:mcpStagingAdmissionKeyV1(manifest,mode),invocation}),
                    owned=>mcpPreparationIdentityV1(workspace,mode,scriptInvocationEnvironment(invocation,process.env),owned));
                  return {output:value??""};
                }});
              if(result.exit!=="ok"){deadline.throwIfAborted();throw Error("MCP source identity "+result.exit);}
              return result.output||undefined;
            });
          };
          await runMcpPreparationFlightV1(identity,async (key,work,waiter) => {
            const result=await runScheduledInvocationV1({args:["mcp-native-preparation",manifest,mode],fingerprint:key,workspace:workspace,environment:{...process.env},write:progress,signal:waiter,work:async context=>{await work(context.signal);}});
            if(result.exit!=="ok"){waiter.throwIfAborted();throw Error("MCP artifact preparation "+result.exit);}
          },async scheduled => {
            const active=AbortSignal.any([signal,scheduled]);
            await withPrerequisite(active,async()=>{
              await prepareCompiler(active);
              return withMcpBuildCapacityV1(`mcp staging ${target}`,active,progress,async()=>{
                progress("[semio-os-mcp] building the owned native publication");
                const built=await withContainedScriptInvocationV1(invocation,inner=>buildMcpArtifactV1(workspace,inner,scriptCompilerAdmissionControlV1(inner,"dev:mcp:build",0,active),progress,{built:finished.built}));
                if(built.status==="failed")throw built.error;
              },{exclusiveKey:mcpStagingAdmissionKeyV1(manifest,mode),invocation});
            });
          },signal,progress,finished);
          return 0;
 };
 return {withPrerequisite,prepareCompiler,stageNative};
}
