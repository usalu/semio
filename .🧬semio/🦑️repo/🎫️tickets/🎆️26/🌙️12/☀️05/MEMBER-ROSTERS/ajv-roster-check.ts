/** 🧾️ Validates the staged roster declarations against the staged roster schema with Ajv, refuses hostile variants, and checks the staged notice tables and route, before the stage is landed. */
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const tree = join(import.meta.dir, "🗑️generated/m/tree");
const live = join(import.meta.dir, "../../../../../../..");
const read = (path: string): unknown => JSON.parse(readFileSync(existsSync(join(tree, path)) ? join(tree, path) : join(live, path), "utf8"));
const law = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎲️space-members-macro/";
const validate = new Ajv({ strict: true, allErrors: true }).compile(read(law + "🧬️roster/🔣️.json") as object);
const fixture = read(law + "🧪️rosters/🔣️.json") as { readonly outsideCode: string; readonly rosters: readonly { readonly declaration: string }[] };
const results: string[] = [];
for (const row of fixture.rosters) {
  const declaration = read(row.declaration) as Record<string, unknown>;
  results.push(`${row.declaration.split("/")[4]} valid=${validate(declaration)} ${JSON.stringify(validate.errors ?? [])}`);
  for (const [name, hostile] of Object.entries({ empty: { ...declaration, members: [] }, code: { ...declaration, outside: { code: "plugin.document-load.failed", route: "on-artifact-kind" } }, extra: { ...declaration, extra: true }, aggregator: { ...declaration, members: [{ variant: "Image", subset: "image", package: "semio-s-artifact-stdio-semio" }] } })) results.push(`  hostile ${name} refused=${!validate(hostile)}`);
}
const notices = read("🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json") as { readonly notices: readonly { readonly code: string; readonly en: string; readonly de: string }[] };
const schema = read("🧰️framework/🔨️modules/🎠️kernel/🧬️schema/🔣️framework-notices/🔣️.json") as object;
const noticeValid = new Ajv({ strict: true, allErrors: true }).compile(schema)(notices);
const row = notices.notices.find((entry) => entry.code === fixture.outsideCode);
results.push(`notices valid=${noticeValid} outside row=${JSON.stringify(row)}`);
const labels = readFileSync(join(tree, "🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts"), "utf8");
const history = readFileSync(join(tree, "🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs"), "utf8");
results.push(`ts label=${labels.includes(`code: "${fixture.outsideCode}", en: "${row?.en}", de: "${row?.de}"`)} rust label=${history.includes(`("${fixture.outsideCode}", "${row?.en}", "${row?.de}")`)}`);
const codes = (text: string) => [...text.matchAll(/"(plugin\.document-load\.[a-z-]+)"/gu)].map((match) => match[1]);
const order = (list: readonly (string | undefined)[]) => list.filter((code, index) => list.indexOf(code) === index).join(",");
results.push(`order fixture==ts ${order(notices.notices.map((entry) => entry.code).filter((code) => code.startsWith("plugin.document-load."))) === order(codes(labels))} fixture==rust ${order(notices.notices.map((entry) => entry.code).filter((code) => code.startsWith("plugin.document-load."))) === order(codes(history))}`);
console.log(results.join("\n"));
