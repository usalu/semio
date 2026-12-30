import { resolve } from "node:path";
import { captureNxAuthorizerSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import selection from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json" with { type: "json" };

const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const entries: Record<string, string> = { door: base + "🏛️sealed/🚪️entry/🟦️.ts" };
for (const [kind, suffix] of Object.entries(selection.properties.kernels.const)) entries[kind] = base + "⌨️command/" + suffix;
const selected = new Set(process.argv.slice(2).filter(value => !value.startsWith("--")));
const budget = Number(process.argv.slice(2).find(value => value.startsWith("--timeout="))?.slice(10) ?? 12000);
for (const [kind, entry] of Object.entries(entries)) {
  if (selected.size > 0 && !selected.has(kind)) continue;
  const started = Date.now();
  try {
    const current = await captureNxAuthorizerSourcesV1(resolve("."), entry, AbortSignal.timeout(budget), { installed: true, report: line => { if (/^walked (?:[1-9]\d{3}|[1-9]\d{4}) files/.test(line) && Number(line.split(" ")[1]) % 512 === 0) console.log(JSON.stringify({ kind, report: line })); } });
    console.log(JSON.stringify({ kind, files: current.manifest.sources.length, ms: Date.now() - started }));
  } catch (error) {
    const cause = error as { message?: string; lineage?: unknown };
    console.log(JSON.stringify({ kind, error: cause.message ?? String(error), lineage: cause.lineage, ms: Date.now() - started }));
  }
}
