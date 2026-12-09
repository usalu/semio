#!/usr/bin/env repo
import { ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { CleanMechanismNewScript } from "./🟦️.ts";

/** 🏗️ The TypeScript owner of the scaffolds the native `repo new` delegates: `subset`, `mutation`, `crates` and `leaves`.
 * @see 🦀️.rs */
const workspace = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(workspace, workspace).register("new", CleanMechanismNewScript);

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, (original) => runScriptMain(router, { invocation: original }));
