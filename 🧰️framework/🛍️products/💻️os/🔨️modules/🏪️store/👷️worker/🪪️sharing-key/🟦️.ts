import type { PersistenceBinding } from "@semio-tech/framework/backbone";

/** 🪪️ What the tabs of one machine share of an open document, and what its outbox rows are filed under: a browser library entry
 * is its own, since a copy carries its original's document id; a hub document, shared across machines, and every other one go
 * by their runtime key. */
export function documentSharingKeyV1(bindings: readonly PersistenceBinding[], runtimeKey: string): string {
  const entry = bindings.some((binding) => binding.kind === "hub") ? undefined : bindings.find((binding) => binding.kind === "browser")?.key;
  return entry === undefined ? runtimeKey : `${runtimeKey}:entry:${entry}`;
}
