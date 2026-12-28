/** 🪶️ Wasm opt of the plugin web materialization: the shipped optimization arguments, the selected tool and the blocking and asynchronous optimization of the extracted core modules. */
import { buildBudgetMs } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { readdirSync, readFileSync, renameSync, statSync } from "node:fs";
import { stripWasmDebugSectionsV1 } from "../🪶️strip-debug/🟦️.ts";
import policySchema from "./🧬️schema/🔣️.json" with { type: "json" };
import { basename, join, resolve } from "node:path";
import { preparedBinaryen } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts";
import { runCmdStatus } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { semioBuildMode } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import type { PluginWebMaterializeContext } from "../🧾️contract/🟦️.ts";

const policy = policySchema.definitions.Policy.const;

/** 🧱️ The largest core Binaryen is given. */
export const MAXIMUM_OPTIMIZED_CORE_BYTES_V1: number = policy.maximumOptimizedCoreBytes;

/** 📏️ Bounds whole-module optimization by the verified core extent. */
export function pluginCoreUsesOptimizerV1(bytes: number): boolean {
  if (!Number.isSafeInteger(bytes) || bytes < 0) throw Error("Finite WebAssembly core extent required");
  return bytes <= policy.maximumOptimizedCoreBytes;
}

/** 🧩️ The component a core module belongs to, by the name jco gave it. */
export function pluginCoreComponentV1(core: string): string {
  return basename(core).replace(/\.core\d*\.wasm$/, "");
}

/** 🎚️ Selects the authored Binaryen passes by the verified core extent: size passes, or speed passes for a component the policy lists. */
export function pluginWasmOptArgsV1(bytes: number, names = process.env.SEMIO_PLUGIN_SYMBOLS === "1", component = "", speedComponents: readonly string[] = policy.speedComponents): readonly string[] {
  const common = names ? [...policy.named, ...policy.common.filter((arg) => !policy.nameDiscarding.includes(arg))] : policy.common;
  if (!pluginCoreUsesOptimizerV1(bytes)) throw Error(`WebAssembly core of ${bytes} code bytes exceeds the optimizer bound of ${policy.maximumOptimizedCoreBytes} bytes; raise the declared bound or shrink the component`);
  return Object.freeze([...(speedComponents.includes(component) ? policy.speed : policy.optimized), ...common]);
}

/** 📏️ The code extent the optimizer bound applies to: retained function names do not count against it. */
export function pluginCoreExtentV1(core: string, names = process.env.SEMIO_PLUGIN_SYMBOLS === "1"): number {
  return names ? stripWasmDebugSectionsV1(readFileSync(core), true).byteLength : statSync(core).size;
}

/** 🪶️ Optimizes extracted component cores with the native tool prepared by the build tool. */
export function optimizePluginCoreModules(outDir: string, componentBase: string, ctx: PluginWebMaterializeContext): void {
  if (!(ctx.optimize ?? (semioBuildMode() === "release" && process.env.SEMIO_WASM_OPT !== "0"))) return;
  const selected = ctx.wasmOptBin ?? process.env.SEMIO_WASM_OPT_BIN;
  const wasmOptBin = selected ? resolve(ctx.repoRoot, selected) : preparedBinaryen(ctx.repoRoot);
  for (const file of readdirSync(outDir)) {
    if (!file.startsWith(`${componentBase}.core`) || !file.endsWith(".wasm")) continue;
    const coreWasm = join(outDir, file);
    const optimized = `${coreWasm}.opt`;
    if (runCmdStatus(wasmOptBin, [coreWasm, ...pluginWasmOptArgsV1(pluginCoreExtentV1(coreWasm), undefined, componentBase), "-o", optimized], { cwd: ctx.repoRoot, budgetMs: buildBudgetMs() }) !== 0) {
      throw new Error(`wasm-opt failed for ${coreWasm}`);
    }
    renameSync(optimized, coreWasm);
  }
}

/** 🎚️ The `wasm-opt` executable a context selects and the exact arguments every shipped core is optimized with. */
export function pluginWasmOptToolV1(ctx: Pick<PluginWebMaterializeContext, "repoRoot" | "wasmOptBin">, bytes: number, component?: string): Readonly<{ command: string; args: readonly string[] }> {
  const selected = ctx.wasmOptBin ?? process.env.SEMIO_WASM_OPT_BIN;
  return Object.freeze({ command: selected ? resolve(ctx.repoRoot, selected) : preparedBinaryen(ctx.repoRoot), args: pluginWasmOptArgsV1(bytes, undefined, component) });
}

/** 🧩️ The extracted core modules jco wrote for one component, in name order. */
export function pluginCoreModuleFilesV1(outDir: string, componentBase: string): readonly string[] {
  return readdirSync(outDir).filter((file) => file.startsWith(`${componentBase}.core`) && file.endsWith(".wasm")).sort();
}

/** 🪶️ Optimizes one extracted core with the size-selected `wasm-opt` policy into `output`, on `ctx.cores` threads (Binaryen's `BINARYEN_CORES`) when the caller holds that many job slots. */
export async function optimizePluginCoreModuleAsync(core: string, output: string, ctx: PluginWebMaterializeContext): Promise<void> {
  const tool = pluginWasmOptToolV1(ctx, pluginCoreExtentV1(core), pluginCoreComponentV1(core));
  try { await captureOwnedCommandV1(tool.command, [core, ...tool.args, "-o", output], ctx.repoRoot, { env: { ...(ctx.environment ?? process.env), ...(ctx.cores === undefined ? {} : { BINARYEN_CORES: String(ctx.cores) }) }, ...(ctx.signal ? { signal: ctx.signal } : {}), ...(ctx.control ? { control: ctx.control } : {}) }); }
  catch (cause) { ctx.signal?.throwIfAborted(); throw new Error(`wasm-opt failed for ${core}`, { cause }); }
}

/** 🪶️ Async twin of {@link optimizePluginCoreModules}: the same ship-mode-only `wasm-opt` pass over every extracted core, spawned without blocking. */
export async function optimizePluginCoreModulesAsync(outDir: string, componentBase: string, ctx: PluginWebMaterializeContext): Promise<void> {
  if (!(ctx.optimize ?? (semioBuildMode() === "release" && process.env.SEMIO_WASM_OPT !== "0"))) return;
  for (const file of pluginCoreModuleFilesV1(outDir, componentBase)) {
    const coreWasm = join(outDir, file);
    await optimizePluginCoreModuleAsync(coreWasm, `${coreWasm}.opt`, ctx);
    renameSync(`${coreWasm}.opt`, coreWasm);
  }
}
