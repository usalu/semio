#!/usr/bin/env repo
/** ✍️ Runs the Norms model refresh through the issued compiler invocation. */
import { resolve } from "node:path";
import { receiveScriptProcessInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { refreshNormsReleaseDescriptorsV1 } from "./🟦️.ts";

if (process.argv.length !== 2) throw Error("The Norms descriptor refresh takes no arguments");
const workspace = resolve(import.meta.dirname, "../../../..");
await receiveScriptProcessInvocation(process.env, invocation => {
  const control = scriptCompilerAdmissionControlV1(invocation, "norms:refresh-release-descriptors", 0);
  return refreshNormsReleaseDescriptorsV1(workspace, invocation, control);
});
