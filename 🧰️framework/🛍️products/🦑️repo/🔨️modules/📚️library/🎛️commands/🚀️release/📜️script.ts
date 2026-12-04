#!/usr/bin/env repo
/** 🧩️ Receives the owned component command without loading unrelated workspace commands. */
import { receiveScriptProcessInvocation, runScriptMain, ScriptRouter } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { rootCommandRegistryV1 } from "../🗂️registry/🟦️.ts";
import { dependencyGateV1 } from "../🗂️registry/🥾️provision/🟦️.ts";

if (import.meta.main) await receiveScriptProcessInvocation(process.env, original => {
  const router = new ScriptRouter(import.meta.dir), registry = rootCommandRegistryV1();
  const command = registry.commands.find(row => row.id === "components");
  if (!command) throw Error("Component command is missing from the root registry");
  const gate = dependencyGateV1(router.repoRoot, registry);
  router.registerGated("components", (invocation, segments) => gate(command, segments, invocation), async () => (await import("./🟦️.ts")).ComponentsScript);
  return runScriptMain(router, { invocation: original });
});
