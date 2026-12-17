/** 📜️ Fixture for build sealed. */
import{startImplementationV1}from"../../🚦️trampoline/🟦️.ts";
import{findSealedRootV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,type SealedResolutionV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureLoaderV1,testPolicyV1}from"./🟦️.ts";
import{withHostSealV1}from"../../../🚪️door/🔏️host-seal/🟦️.ts";
import{repinPartitionGroupV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";

/** 🚦️ A front door script of a fixture workspace (the promotion rule of the real policy, or the one `FIXTURE_PROMOTION` names, with the settle window `FIXTURE_SETTLE` names in milliseconds): the trampoline in front, a promoter that is the real store protocol over the fixture capture (or one that fails, when `FIXTURE_PROMOTER=broken`). */
const root=findSealedRootV1(process.env.FIXTURE_ROOT!),argv=process.argv.slice(2),rule=process.env.FIXTURE_PROMOTION;
const promote=process.env.FIXTURE_PROMOTER==="broken"?async()=>{throw Error("the promoter does not load");}:async(workspace:string,entry:string,environment:NodeJS.ProcessEnv,write:(text:string)=>void,stage?:boolean)=>resolveSealedImplementationV1(workspace,sealedEntryOfV1(workspace,entry,testPolicyV1),{capture:fixtureCaptureV1(workspace,entry),loader:fixtureLoaderV1,policy:testPolicyV1,environment,write,...stage?{stage:true}:{}});
const commit=async(workspace:string,entry:string,staged:never,environment:NodeJS.ProcessEnv,write:(text:string)=>void,tested:Readonly<Record<string,unknown>>|null)=>commitStagedSealedV1(workspace,sealedEntryOfV1(workspace,entry,testPolicyV1),staged as SealedResolutionV1,{policy:testPolicyV1,environment,write,tested});
const discard=(workspace:string,entry:string,staged:never)=>discardStagedSealedV1(sealedEntryOfV1(workspace,entry,testPolicyV1),staged as SealedResolutionV1);
try{await withHostSealV1(root,process.env,environment=>startImplementationV1(root,argv,environment,{entry:"tool/entry.ts",promote,commit,discard,...(rule==="explicit"||rule==="drift"?{policy:{...sealedPolicyV1,promotion:{...sealedPolicyV1.promotion,rule,...process.env.FIXTURE_SETTLE?{settleMilliseconds:Number(process.env.FIXTURE_SETTLE)}:{}}}}:{})}),{repin:(root,digest)=>repinPartitionGroupV1(root,digest,testPolicyV1),release:(root,token)=>releasePartitionPinV1(root,token,testPolicyV1)});}catch(error){process.stderr.write(`${(error as Error).message}\n`);process.exitCode=1;}
