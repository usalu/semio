#!/usr/bin/env repo
import { ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { SetupScript } from "./🟦️.ts";

/** 🔧️ The TypeScript owner of the one subcommand the native `repo setup` delegates: `deps`.
 * @see 🦀️.rs */
const workspace = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(workspace, workspace).register("setup", SetupScript);

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, (original) => runScriptMain(router, { invocation: original }));
