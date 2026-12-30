import { statSync } from "node:fs";
import { join, resolve } from "node:path";
import { depInfoSourcesV1, usedRelativeV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";

/** 🧾️ Finds checkout inputs named by Cargo's linked artifact dep-info. */
export function linkedComponentPaths(source: string, compilerRoot: string, depInfo: string): string[] {
  const paths = new Set<string>();
  for (const input of depInfoSourcesV1(depInfo)) {
    const path = usedRelativeV1(compilerRoot, resolve(compilerRoot, input));
    if (path === undefined) continue;
    if (!statSync(join(source, path), { throwIfNoEntry: false })?.isFile()) throw Error(`Linked input missing from frozen source: ${path}`);
    paths.add(path);
  }
  if (paths.size === 0) throw Error("No linked component inputs were found under the compiler source root");
  return [...paths].sort();
}
