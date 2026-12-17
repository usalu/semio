import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "@semio-tech/process/routing";
import type { CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";

export async function runRasterCollaboration(invocation: ScriptInvocation, control: CompilerAdmissionControl): Promise<void> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  assert.equal(realpathSync(authority.repositoryRoot), realpathSync(resolve(import.meta.dir, "../../../../../../..")));
  assert.equal(authority.original.buildMode, "release");
  console.log("Raster collaboration release authority verified");
}
