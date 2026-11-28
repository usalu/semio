#!/usr/bin/env repo
import { receiveScriptProcessInvocation, ScriptRouter, runScriptMain } from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { SupportScript } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import { OriginalGuestLoanScript, OriginalInferenceWireSourceScript, SqliteSnapshotSchemaScript, TickPayloadSourceScript } from "../X3/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
const router = new ScriptRouter(dirname(fileURLToPath("file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"))).register("test-sqlite-snapshot-schema",SqliteSnapshotSchemaScript).register("support", SupportScript).register("test-tick-payload",TickPayloadSourceScript).register("test-original-guest-loan",OriginalGuestLoanScript).register("test-original-inference-wire-source",OriginalInferenceWireSourceScript);
if (isMainModuleV1(import.meta.url) && process.argv[2] === "test") {
  const selected = process.argv[3];
  const root = resolve("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript", "../../../../../../.."), { runOwnedCommand } = await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
  if (selected === "catalog-composition") await runOwnedCommand(process.execPath, ["test", fileURLToPath(new URL("../../📇️registry/🧪️tests/🧩️composition/🟦️.ts", "file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"))], root, "catalog-composition", 300000, { env: process.env });
  else if (selected === "catalog-receivers") await runOwnedCommand(process.execPath, [resolve(root, "node_modules/vitest/vitest.mjs"), "run", "--config", fileURLToPath(new URL("../../📇️registry/🧪️tests/🧩️composition/🎚️config/🟦️.ts", "file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"))], root, "catalog-receivers", 300000, { env: { ...process.env, SEMIO_TEST_LEVEL: "full" } });
  else if (selected === "lifecycle") await runOwnedCommand(process.execPath, ["test", fileURLToPath(new URL("../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🟦️.ts", "file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"))], root, "plugin-lifecycle", 300000, { env: process.env });
  else if (selected === "mounted-owner") await runOwnedCommand(process.execPath, ["test", fileURLToPath(new URL("../../🏇️mounted-owner/🧪️tests/🟦️.ts", "file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"))], root, "mounted-owner", 300000, { env: process.env });
  else throw new Error("Unknown plugin test selection");
} else if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
