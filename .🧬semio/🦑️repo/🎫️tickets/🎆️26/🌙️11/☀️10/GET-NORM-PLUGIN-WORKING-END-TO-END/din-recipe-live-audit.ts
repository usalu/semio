#!/usr/bin/env repo
import assert from "node:assert/strict";
import {join,resolve} from "node:path";
import {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withRequestedIssuedResourceControlV1,scriptResourceProcessEnvironmentV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import {nativeCallerPhaseV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {cargoPreparationControlV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {cargoPreparationProgramSourcesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";
import custodySchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧬️schema/🔣️.json" with {type:"json"};

import {cargoWorkspaceForManifest,prepareCargoOwnersControlledV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
const root=resolve(import.meta.dirname,"../../../../../../.."),environment={...process.env,SEMIO_BUILD_MODE:"prototype"};issueRepositoryScriptProvidersV1(environment);
const capabilities=await createBuildBootstrapCapabilitiesV1(root,["run","@semio-tech/norm-din4108-rs:test"],environment),envelope=createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"din-recipe-audit",maximumElapsedMilliseconds:180000}),capabilities,Date.now());
await withScriptProcessEnvelope(envelope,async invocation=>{const control=scriptCompilerAdmissionControlV1(invocation,"din:recipe-audit",180000),phase=nativeCallerPhaseV1(invocation,root,control),preparation=cargoPreparationControlV1(phase),manifest="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml",scope=cargoWorkspaceForManifest(root,manifest),observations=new Map();const result=await prepareCargoOwnersControlledV1(root,scope,preparation,["semio-s-artifact-norm-din4108-inferences","semio-s-artifact-norm-din4108-editor"],undefined,observations,()=>{throw Error("DIN selected graph contains a preparation recipe")});console.log(JSON.stringify({workspace:scope.manifest,packages:2,ran:result.ran,recipes:result.recipes.length,manifests:result.manifests,owners:result.owners,observations:observations.size}));});
