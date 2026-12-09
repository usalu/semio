import { readdirSync } from "node:fs";
import { sayVerifyV1, refuseVerifyV1 } from "../📖️texts/🟦️.ts";
import policy from "./🔣️.json" with { type: "json" };

/** 🧹️ The allowlist of the repository root: checked-in entries, ignored per-machine entries and the generated names of the latter. */
export type RootHygienePolicyV1 = Readonly<{ version: 1; allowed: readonly string[]; machineState: readonly string[]; machineStatePatterns: readonly string[] }>;

/** 🔎️ The entries of `entries` that the policy does not allow, sorted, so a stray flag directory, redirect file or cache created against the working directory fails instead of piling up.
 * @see ./🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function rootHygieneBreachesV1(entries: readonly string[], rules: RootHygienePolicyV1 = policy as RootHygienePolicyV1): readonly string[] {
  const names = new Set([...rules.allowed, ...rules.machineState].map((name) => name.normalize("NFC")));
  const patterns = rules.machineStatePatterns.map((pattern) => new RegExp(pattern, "u"));
  return entries.filter((entry) => !names.has(entry.normalize("NFC")) && !patterns.some((pattern) => pattern.test(entry.normalize("NFC")))).sort((left, right) => (left < right ? -1 : left > right ? 1 : 0));
}

/** 🚦️ `verify root-hygiene`: lists every unexpected root entry and refuses when there is one. */
export function runRootHygieneV1(root: string): void {
  const entries = readdirSync(root);
  const breaches = rootHygieneBreachesV1(entries);
  for (const name of breaches) sayVerifyV1("root-hygiene.unexpected-entry", { name }, "error");
  if (breaches.length > 0) throw refuseVerifyV1("breach", "root-hygiene.breach", { breaches: breaches.length });
  sayVerifyV1("root-hygiene.clean", { entries: entries.length });
}
