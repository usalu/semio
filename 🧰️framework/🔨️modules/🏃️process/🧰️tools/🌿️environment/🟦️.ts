import { join } from "node:path";
import { gitQuietEnvironmentV1 } from "../🌿️git/🔕️monitor/🟦️.ts";
import { TOOL_REGISTRY_V1, type ToolEntryV1, type ToolRegistryV1 } from "../📖️registry/🟦️.ts";

/** 🔌️ What the environment of a tool run depends on besides the registry. */
export type ToolEnvironmentContextV1 = Readonly<{ platform?: NodeJS.Platform; root: string; cacheDirectory?: (...segments: string[]) => string }>;

const flag = (platform: NodeJS.Platform): "iu" | "u" => platform === "win32" ? "iu" : "u";

/** 🧷️ Matches an environment variable name against a pattern whose `*` stands for any characters; Windows names ignore case. */
export function toolEnvironmentNameMatchesV1(pattern: string, name: string, platform: NodeJS.Platform = process.platform): boolean {
  return new RegExp(`^${pattern.replace(/[.+^$()|\\[\]{}?]/gu, "\\$&").replace(/\*/gu, ".*")}$`, flag(platform)).test(name);
}

/** 🔡️ The identity of an authored environment variable on the selected platform. */
export const toolEnvironmentKeyV1 = (name: string, platform: NodeJS.Platform): string => platform === "win32" ? name.replace(/[a-z]/gu, letter => letter.toUpperCase()) : name;

function entries<T>(values: Readonly<Record<string, T>>, platform: NodeJS.Platform): Map<string, T> {
  const pairs = Object.entries(values);
  if (platform !== "win32") return new Map(pairs);
  pairs.sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0);
  const canonical = new Map<string, T>();
  for (const [name, value] of pairs) {
    const variable = toolEnvironmentKeyV1(name, platform);
    if (!canonical.has(variable)) canonical.set(variable, value);
  }
  return canonical;
}

/** 🔠️ Normalizes names received from a registered tool host, including plain copies of the Windows process environment. */
export function registeredEnvironmentV1(environment: Readonly<Record<string, string | undefined>>, platform: NodeJS.Platform): Readonly<Record<string, string | undefined>> {
  if (platform !== "win32") return environment;
  return Object.fromEntries(entries(Object.fromEntries(Object.entries(environment).filter(([, value]) => value !== undefined)), platform));
}

/** 🌿️ Builds the environment of one tool run: the ambient variables filtered by the registry (IDE and debugger injections are always dropped, `allowlist` tools keep only the base and their own), then the tool's fixed values and cache directories, then what the caller passed explicitly; git never asks the file monitor of a checkout.
 * @see ../🌿️git/🔕️monitor/🟦️.ts */
export function toolEnvironmentV1(entry: ToolEntryV1, ambient: Readonly<Record<string, string | undefined>>, explicit: Readonly<Record<string, string | undefined>>, context: ToolEnvironmentContextV1, registry: ToolRegistryV1 = TOOL_REGISTRY_V1): Record<string, string> {
  const platform = context.platform ?? process.platform, matches = (patterns: readonly string[], name: string): boolean => patterns.some(pattern => toolEnvironmentNameMatchesV1(pattern, name, platform));
  const denied = [...registry.environment.deny, ...entry.environment.deny], kept = entry.environment.mode === "allowlist" ? [...registry.environment.base, ...entry.environment.pass] : undefined;
  const result = new Map<string, string>();
  for (const [name, value] of Object.entries(registeredEnvironmentV1(ambient, platform))) {
    if (value === undefined || matches(denied, name)) continue;
    if (kept !== undefined && !matches(kept, name)) continue;
    result.set(name, value);
  }
  for (const [name, value] of entries(entry.environment.set, platform)) result.set(name, value);
  for (const name of entry.environment.rootVariables ?? []) result.set(toolEnvironmentKeyV1(name, platform), context.root);
  const cache = context.cacheDirectory ?? ((...segments: string[]) => join(context.root, ".🧬semio", "🦑️repo", "⚡️cache", ...segments));
  for (const [name, segments] of entries(entry.environment.cacheDirectories ?? {}, platform)) {
    if (!result.has(name)) result.set(name, cache(...segments));
  }
  for (const [name, value] of entries(explicit, platform)) {
    if (value === undefined) result.delete(name); else result.set(name, value);
  }
  result.set("SEMIO_TOOL_RUN", entry.id);
  return entry.id === "git" ? gitQuietEnvironmentV1(Object.fromEntries(result)) : Object.fromEntries(result);
}
