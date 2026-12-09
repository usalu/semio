import { refuseBuildV1 } from "../../../../../../../../📖️texts/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{repositoryRustScopedCompilerIdentityV1,type RepositoryRustToolchainV1}from"../../../../../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
const key=(value:OverlayRustBindingV1)=>JSON.stringify([value.version,value.target,value.generation,value.program,value.sysroot,value.linker,value.request,value.source]);
/** 🦀️ Names one live sealed compiler generation and its exact selected target. */
export type OverlayRustBindingV1=Readonly<{version:1;target:string;generation:string;program:string;sysroot:string;linker:string;request:string;source:string}>;
/** 🧬️ Captures a Rust identity only from the actual live scoped generation reader. */
export async function captureOverlayRustBindingV1(generation:RepositoryRustToolchainV1,target:string,original:ScriptInvocation,control:ResourceLeaseControl):Promise<OverlayRustBindingV1>{
 requireIssuedResourceControlInvocationV1(control,original);checkResourceLeaseControl(control);checkScriptInvocation(original);
 const first=repositoryRustScopedCompilerIdentityV1(generation,control,target);await generation.recheck();checkResourceLeaseControl(control);checkScriptInvocation(original);
 const second=repositoryRustScopedCompilerIdentityV1(generation,control,target);if(JSON.stringify(first)!==JSON.stringify(second))throw refuseBuildV1("failed","resident.rust-compiler-generation-changed");
 const binding={version:1 as const,target,...second,request:generation.request,source:generation.sourceDigest};if(validateJsonSchemaSubset(schema,binding).length)throw refuseBuildV1("invalid","resident.closed-sealed-rust-binding-required");return Object.freeze(binding);
}
/** 🔒️ Keeps the live Rust identity bound across an operation and refuses a changed generation. */
export async function withBoundOverlayRustToolchainV1<T>(generation:RepositoryRustToolchainV1,expected:OverlayRustBindingV1,original:ScriptInvocation,control:ResourceLeaseControl,body:(binding:OverlayRustBindingV1)=>Promise<T>):Promise<T>{
 if(validateJsonSchemaSubset(schema,expected).length)throw refuseBuildV1("invalid","resident.closed-sealed-rust-binding-required");const bound=key(expected),target=expected.target,first=await captureOverlayRustBindingV1(generation,target,original,control);if(key(first)!==bound)throw refuseBuildV1("failed","resident.rust-compiler-binding-changed");
 const result=await body(first),last=await captureOverlayRustBindingV1(generation,target,original,control);if(key(last)!==bound)throw refuseBuildV1("failed","resident.rust-compiler-binding-changed-during-read");return result;
}
