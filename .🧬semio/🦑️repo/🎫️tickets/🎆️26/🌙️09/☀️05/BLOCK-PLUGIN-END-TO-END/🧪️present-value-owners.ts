import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const fixture = JSON.parse(await readFile(new URL("./🧫️present-value-owners.json", import.meta.url), "utf8"));
const { formSourceResolverV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🪟️sources/🟦️.ts"));
const source = (owner: string) => ({ owner, describe: async () => ({}), read: async () => ({}) });
const hosted = new Map([["guest", source("guest")], ["other", source("other")], ["guest::nested", source("nested")], ["unavailable", null]]);
for (const row of fixture) {
  const select = formSourceResolverV1(source("primary"), hosted, row.active ?? undefined);
  const form = { kind: row.windowId === null ? "command" : "pane", key: "size", action: "set-size", serial: 1, windowId: row.windowId ?? undefined };
  assert.equal(select(form)?.owner ?? null, row.owner, JSON.stringify(row));
}
console.log("Present-value forms use their exact live program owner");
