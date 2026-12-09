#!/usr/bin/env repo
/** 🧩️ Receives the owned `components` and `release` build drivers of the native `repo components` and `repo release` commands under the script envelope that `repo run` issues. */
import { ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ComponentsScript, ReleaseScript } from "./🟦️.ts";

const root = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(root, root).register("components", ComponentsScript).register("release", ReleaseScript);
await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
