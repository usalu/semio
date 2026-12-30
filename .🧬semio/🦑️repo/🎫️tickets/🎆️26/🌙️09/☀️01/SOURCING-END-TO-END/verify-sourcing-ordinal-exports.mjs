import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import contracts from "./store-ordinal-exports-dec29.json" with { type: "json" };

const store = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store";

/** 🧾️ Checks explicit Store facade exports in an exact source root without starting Cargo. */
export async function inspectOrdinalExports(root) {
  const sources = new Map();
  const findings = [];
  for (const { file, item, symbols } of contracts) {
    if (!sources.has(file)) sources.set(file, await readFile(join(root, store, file), "utf8"));
    const text = sources.get(file);
    const start = text.indexOf("\n" + item);
    const end = start < 0 ? -1 : text.indexOf(";", start + item.length);
    const exported = end < 0 ? [] : text.slice(start + item.length + 1, end).match(/[A-Za-z_][A-Za-z_0-9]*/gu) ?? [];
    for (const symbol of symbols) {
      if (!exported.includes(symbol)) findings.push({ file, symbol });
    }
  }
  return findings;
}

if (import.meta.main) {
  const root = process.argv[2];
  assert.ok(root, "Pass a live or frozen source root");
  const findings = await inspectOrdinalExports(root);
  console.log(JSON.stringify({ root, findings }, null, 2));
  if (findings.length) process.exitCode = 1;
}
