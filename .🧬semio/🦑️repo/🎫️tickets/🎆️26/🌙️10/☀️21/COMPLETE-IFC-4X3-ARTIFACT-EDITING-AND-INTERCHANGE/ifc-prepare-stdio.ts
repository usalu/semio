#!/usr/bin/env repo
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const workspace = process.cwd();
const load = (path: string) => import(pathToFileURL(resolve(workspace, path)).href);
const { receiveOrOpenScriptProcessInvocationV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { runStdioPreparationV1 } = await load("🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🛠️prepare/🟦️.ts");
const packageRoot = resolve(workspace, "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust");
await receiveOrOpenScriptProcessInvocationV1(process.env, "stdio-preparation", async () => {
  if (!runStdioPreparationV1(["prepare-owner", "stdio-cad"], workspace, packageRoot)) throw new Error("CAD preparation refused");
  if (!runStdioPreparationV1(["prepare"], workspace, packageRoot)) throw new Error("Stdio preparation refused");
});
