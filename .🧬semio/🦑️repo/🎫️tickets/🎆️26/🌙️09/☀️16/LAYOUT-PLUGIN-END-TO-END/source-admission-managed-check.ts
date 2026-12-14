#!/usr/bin/env repo
import { resolve } from "node:path";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveScriptProcessInvocation, scriptInvocationBudget, scriptInvocationEnvironment } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const testFile = resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🧪️tests/🟦️.ts");

if (import.meta.main) {
  await receiveScriptProcessInvocation(process.env, async invocation => {
    await runOwnedCommand(process.execPath, ["test", testFile], root, "process:source-admission", scriptInvocationBudget(invocation, 30_000), {
      env: scriptInvocationEnvironment(invocation, process.env),
      signal: invocation.control.signal,
    });
  });
}
