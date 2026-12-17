import { lstatSync, statSync } from "node:fs";
import { join } from "node:path";
import {isRustPartitionSetupV1,isToolsSetupAllV1} from "../../🧰️tool-setup/🎯️role-scope/🟦️.ts";

/** 🌱️ Selects only the dedicated Darwin Rust toolchain for private source recovery. */
export function isRustSetupRecoveryV1(platform:string,args:readonly string[],dedicated:boolean,kernels:number,inherited:boolean):boolean{
 const words=args[0]==="repo"?args.slice(1):args;
 return platform==="darwin"&&dedicated&&!inherited&&kernels>0&&isRustPartitionSetupV1(words)&&!isToolsSetupAllV1(words);
}

/** 🏚️ Tests the checkout binding itself; inaccessible or non-directory bindings fail closed. */
export function dependencyBindingUnavailableV1(root: string): boolean {
  const path = join(root, "node_modules");
  try {
    const binding = lstatSync(path);
    if (!binding.isSymbolicLink()) return false;
    try { statSync(path); return false; } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return true;
      throw error;
    }
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return true;
    throw error;
  }
}

/** 🌱️ Selects only the exact dependency recovery command when its binding is unavailable. */
export function isDependencyRecoveryV1(args: readonly string[], missing: boolean): boolean {
  const command = args[0] === "repo" ? args.slice(1) : args;
  return missing && command.length === 2 && command[0] === "dependencies" && command[1] === "ensure";
}

export interface RecoveryStageV1<T> { readonly status: string; readonly pointer: T }
export interface RecoveryPortsV1<T, P> {
  stage(entry: string): Promise<RecoveryStageV1<T>>;
  pin(door: T, kernel: T): P | undefined;
  run(door: T, pin: P): Promise<number>;
  release(pin: P): boolean;
  discard(entry: string, value: RecoveryStageV1<T>): void | Promise<void>;
}

/** 🔒️ Runs an isolated candidate pair without committing either shared pointer. */
export async function runDependencyRecoveryV1<T, P>(door: string, kernel: string, ports: RecoveryPortsV1<T, P>): Promise<number> {
  const held: [string, RecoveryStageV1<T>][] = [];
  let pin: P | undefined;
  let first: T | undefined;
  try {
    for (const entry of [door, kernel]) {
      const value = await ports.stage(entry);
      if (value.status === "staged") held.push([entry, value]);
      if (value.status !== "staged") return 1;
      if (entry === door) { first = value.pointer; continue; }
      pin = ports.pin(first!, value.pointer);
      if (pin === undefined) return 1;
      return await ports.run(first!, pin);
    }
    return 1;
  } finally {
    if (pin !== undefined && !ports.release(pin)) throw Error("Dependency recovery pin release refused");
    for (const [entry, value] of held.reverse()) await ports.discard(entry, value);
  }
}
