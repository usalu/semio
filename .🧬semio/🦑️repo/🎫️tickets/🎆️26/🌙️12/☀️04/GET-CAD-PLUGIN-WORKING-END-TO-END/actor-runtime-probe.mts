import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const fromRoot=path=>pathToFileURL(resolve(path)).href;
const {buildClosedBrowserActorArtifactV1}=await import(fromRoot("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📜️script.ts"));
const {scriptCompilerAdmissionControlV1}=await import(fromRoot("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts"));
const {createScriptProcessEnvelope,withScriptProcessEnvelope}=await import(fromRoot("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const artifactDirectory=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated");
mkdirSync(artifactDirectory,{recursive:true});
process.env.SEMIO_TEST_ARTIFACT_DIR=artifactDirectory;
const component=Uint8Array.of(0,97,115,109,13,0,1,0);
const reachedCodegen=new Error("qualified runtime reached actor codegen");
const envelope=createScriptProcessEnvelope({version:1,owner:"browser-bundle",maximumElapsedMilliseconds:10000},{},Date.now());
const phases=new Set<string>();
await withScriptProcessEnvelope(envelope,invocation=>assert.rejects(
  buildClosedBrowserActorArtifactV1(component,invocation,scriptCompilerAdmissionControlV1(invocation,"browser:canonical",0),{
    progress(phase,completed,total){
      phases.add(phase);
      if(phase==="codegen"&&completed===0&&total===component.byteLength)throw reachedCodegen;
    },
  }),
  error=>error===reachedCodegen,
));
assert(phases.has("snapshot")&&phases.has("policy")&&phases.has("codegen"));
process.stdout.write(JSON.stringify({parent:process.versions.bun?"bun":"node",qualified:"bun@1.4.2",checkpoints:[...phases]})+"\n");
