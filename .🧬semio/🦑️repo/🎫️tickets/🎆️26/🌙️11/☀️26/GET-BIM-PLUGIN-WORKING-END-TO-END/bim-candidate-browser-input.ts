import assert from "node:assert/strict";
import { lstat } from "node:fs/promises";
import { isAbsolute,join } from "node:path";
import { argumentsV1,provenanceInputsV1,verifySourceDigestsV1 } from "./bim-acceptance-runner.mjs";

export const bimComponentSourcePathV1="🌎️hub/🧩️compositions/🏙️bim/🧩️component/🦀️.rs";

/** 🧬 Selects the BIM crate entry only when actual WASI provenance uniquely proves the candidate bytes. */
export async function bimBrowserCompilerInputV1(native:unknown,compilerRoot:string,sourceRoot:string,signal?:AbortSignal){
  signal?.throwIfAborted();
  const path=bimComponentSourcePathV1;
  assert.ok(isAbsolute(compilerRoot)&&isAbsolute(sourceRoot)&&(await lstat(join(sourceRoot,path))).isFile(),
    "Expected the physical BIM component entry in the candidate");
  const actual=await verifySourceDigestsV1(sourceRoot,provenanceInputsV1(native,compilerRoot,[path]),new Map());
  signal?.throwIfAborted();
  const sha256=actual.get(path);
  assert.match(sha256??"",/^[a-f0-9]{64}$/u);
  return {path,sha256:sha256!};
}

/** 🗺 Builds the exact English and German release acceptance arguments through the owned parser. */
export function bimBrowserAcceptanceArgsV1(input:Readonly<{
  candidate:string;candidatePin:string;sourceRoot:string;sourceOrigin:string;sourceCut:string;
  build:Readonly<{path:string;pin:string}>;provenance:string;component:string;
  compilerInput:Readonly<{path:string;sha256:string}>;
}>){
  const args=["--pages-full","--site",input.candidate,"--candidate-pin",input.candidatePin,"--publication","release",
    "--source-root",input.sourceRoot,"--source-origin",input.sourceOrigin,"--source-cut",input.sourceCut,
    "--provenance",input.provenance,"--guarded-build",input.build.path,"--guarded-build-sha256",input.build.pin,
    "--component-sha256",input.component,"--source-sha256",input.compilerInput.sha256+"="+input.compilerInput.path];
  argumentsV1(args);
  return args;
}
