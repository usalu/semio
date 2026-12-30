/** 🪝️ Lets Node read JSON imports without an attribute, as Bun does. */
import { registerHooks } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
registerHooks({ load(url, context, next) { return url.startsWith("file:") && new URL(url).pathname.endsWith(".json") ? { format: "json", shortCircuit: true, source: readFileSync(fileURLToPath(url), "utf8"), importAttributes: { type: "json" } } : next(url, context); }, resolve(specifier, context, next) { const found = next(specifier, context); return found.url.endsWith(".json") ? { ...found, importAttributes: { type: "json" } } : found; } });
