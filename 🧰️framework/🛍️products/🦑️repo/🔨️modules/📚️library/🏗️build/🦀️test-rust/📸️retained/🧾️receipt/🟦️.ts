import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {verifyFleetDocumentV1,type FleetRegistryV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {RetainedRustSelectorV1} from "../🟦️.ts";

export const RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1="retained-rust-execution-v1";

export type RetainedRustExecutionAuthorityV1=Readonly<{
 platform:"darwin"|"linux"|"win32";
 arch:"arm64"|"x64";
 triple:string;
 compiler:Readonly<{generation:string;program:string;sysroot:string;linker:string}>;
 store:Readonly<{allocation:string;backing:string}>;
 capacity:Readonly<{id:string;parallelism:number}>;
}>;
export type RetainedRustExecutionInvocationV1=Readonly<{
 version:1;worker:string;nonce:string;selector:RetainedRustSelectorV1;binary:string;implementationDigest:string;authority:RetainedRustExecutionAuthorityV1;
}>;
export type RetainedRustHarnessOutcomeV1=Readonly<{
 verdict:"passed"|"failed";exitCode:number;executed:1;ignored:0;executableDigest:string;terminalDigest:string;
}>;
type Receipt=Readonly<{version:1;invocation:RetainedRustExecutionInvocationV1;harness:RetainedRustHarnessOutcomeV1;signature:string}>;

const invocationMaterial=({version,worker,nonce,selector,binary,implementationDigest,authority}:RetainedRustExecutionInvocationV1)=>{
 const {platform,arch,triple,compiler,store,capacity}=authority;
 const {generation,program,sysroot,linker}=compiler;
 return [version,worker,nonce,[selector.digest,selector.manifest,selector.package,selector.target.kind,selector.target.kind==="test"?selector.target.name:null,selector.filter],binary,implementationDigest,[platform,arch,triple,[generation,program,sysroot,linker],[store.allocation,store.backing],[capacity.id,capacity.parallelism]]];
};

/** ✍️ Encodes the closed invocation and exact observed harness terminal for the existing fleet document signer. */
export function retainedRustReceiptTextV1(invocation:RetainedRustExecutionInvocationV1,harness:RetainedRustHarnessOutcomeV1):string{
 if(validateJsonSchemaSubset(schema.definitions.RetainedExecutionInvocation,invocation,schema).length||
  validateJsonSchemaSubset(schema.definitions.RetainedHarnessOutcome,harness,schema).length||
  (harness.verdict==="passed")!==(harness.exitCode===0))throw Error("Exact retained Rust invocation and harness outcome required");
 const {verdict,exitCode,executed,ignored,executableDigest,terminalDigest}=harness;
 return JSON.stringify([invocationMaterial(invocation),[verdict,exitCode,executed,ignored,executableDigest,terminalDigest]]);
}

/** 🔏️ Authenticates a worker document against the already issued invocation, compiler, store and capacity identity. */
export async function verifyRetainedRustWorkerReceiptV1(value:unknown,expected:RetainedRustExecutionInvocationV1,registry:FleetRegistryV1):Promise<RetainedRustHarnessOutcomeV1>{
 if(validateJsonSchemaSubset(schema.definitions.RetainedExecutionReceipt,value,schema).length)throw Error("Closed retained Rust execution receipt required");
 const {invocation,harness,signature}=value as Receipt;
 const outcome=Object.freeze({...harness}),text=retainedRustReceiptTextV1(invocation,outcome);
 if(retainedRustReceiptTextV1(expected,outcome)!==text)throw Error("Exact issued retained Rust worker invocation required");
 if(!await verifyFleetDocumentV1(registry,expected.worker,"worker",RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,text,signature))throw Error("Authenticated retained Rust worker receipt required");
 return outcome;
}
