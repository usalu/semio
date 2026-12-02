import { resolve } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
const { canonicalGoPlan } = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts"));
const moduleRoot = resolve(process.argv[2] ?? "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp");
const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️01/BIND-MCP-SERVER-TO-REPOSITORY-ROOT/🗑️generated");
mkdirSync(generated, { recursive: true });
writeFileSync(resolve(generated, process.argv[3] ?? "overlay.json"), JSON.stringify({ Replace: canonicalGoPlan(moduleRoot).replacements }));
