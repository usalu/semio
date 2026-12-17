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

import {requireRepositoryCompilerCaseV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts";
const root=resolve(import.meta.dirname,"../../../../../../.."),environment={...process.env,SEMIO_BUILD_MODE:"prototype"};issueRepositoryScriptProvidersV1(environment);
const capabilities=await createBuildBootstrapCapabilitiesV1(root,["run","@semio-tech/framework-rs:test-core-modules"],environment),envelope=createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"compiler-case-mounted-issuer",maximumElapsedMilliseconds:60000}),capabilities,Date.now());
await withScriptProcessEnvelope(envelope,async invocation=>{const control=scriptCompilerAdmissionControlV1(invocation,"compiler:case:mounted",60000);await requireRepositoryCompilerCaseV1(root,control);console.log(JSON.stringify({backend:process.env.SEMIO_NATIVE_STORAGE_BACKEND,preflight:"passed",physicalProof:"deferred-to-issued-compiler-store"}));});
