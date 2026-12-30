import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

/** 🧷️ Mount the ticket-only live Source test only after the Source preflight is applied. */
const mode = process.argv[2];
if (mode !== "--check" && mode !== "--apply") throw new Error("Use --check or --apply");
const root = process.cwd();
const parent = join(root, "🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/🦀️.rs");
const target = join(dirname(parent), "history-source-free.rs");
const context = join(root, "🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs");
const draft = join(import.meta.dir, "history-source-live.draft.rs");
for (const path of [parent, target, context]) if (path.length > 256) throw new Error(`Path exceeds 256 characters: ${path}`);
const anchor = '#[path="receiving-floor.rs"]\nmod receiving_floor;';
const text = readFileSync(parent, "utf8");
const occurrences = text.split(anchor).length - 1;
if (occurrences !== 1) throw new Error(`Expected exactly one module anchor, found ${occurrences}`);
if (existsSync(target)) throw new Error(`Target already exists: ${target}`);
const preflight = readFileSync(context, "utf8").includes("pub fn optional_native_receiving_funded(");
if (mode === "--apply" && !preflight) throw new Error("Apply the Source preflight before mounting this test");
const module = '#[path="history-source-free.rs"]\nmod history_source_free;\n\n';
const body = readFileSync(draft, "utf8");
if (mode === "--apply") {
  writeFileSync(target, body);
  writeFileSync(parent, text.replace(anchor, module + anchor));
}
console.log(JSON.stringify({ mode, parent: resolve(parent), target: resolve(target), sourcePreflightPresent: preflight, draftBytes: Buffer.byteLength(body) }));
