/** 🧰️ Checks and applies exact regenerated format dependency regions. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio");
const conversions = resolve(root, "🧩️composition/🔗️conversions");
const { admitSemioConversionsV1, renderConversionDependenciesV1, selectSemioConversionDependenciesV1 } = await import(pathToFileURL(resolve(conversions, "🟦️.ts")).href);
const raw = JSON.parse(readFileSync(resolve(conversions, "🔣️.json"), "utf8"));
const schema = JSON.parse(readFileSync(resolve(conversions, "🧬️schema/🔣️.json"), "utf8"));
assert.ok(new Ajv({ strict: true }).validate(schema, raw));
const authority = admitSemioConversionsV1(raw);

const begin = "# 🧩️ Capability Dependencies\n";
const stop = "# /🧩️ Capability Dependencies";
const support = { document: "exchange-document", presentation: "exchange-deck", value: "exchange-table" };
const plan = new Map<string, { before: string; after: string }>();
for (const row of authority.conversions) {
  const path = resolve(root, row.manifest);
  const before = readFileSync(path, "utf8");
  const parsed = Bun.TOML.parse(before) as { dependencies: Record<string, unknown> };
  const rendered = renderConversionDependenciesV1(row, before);
  const [outside, region] = before.split(begin);
  let [held, tail] = region.split(stop);
  const direct = (Bun.TOML.parse("[dependencies]\n" + held) as { dependencies: Record<string, unknown> }).dependencies ?? {};
  const supportKey = support[row.subset as keyof typeof support];
  const manual = supportKey ? "semio-s-artifact-stdio-" + supportKey : undefined;
  let prefix = outside;
  for (const target of row.targets) {
    if (!Object.hasOwn(parsed.dependencies, target) || Object.hasOwn(direct, target)) continue;
    const matcher = new RegExp(`^${target}\\s*=.*\\n`, "m");
    if (matcher.test(prefix)) prefix = prefix.replace(matcher, "");
    else {
      const afterRegion = tail.split("\n[", 1)[0];
      assert.ok(matcher.test(afterRegion), target);
      tail = afterRegion.replace(matcher, "") + tail.slice(afterRegion.length);
    }
  }
  if (manual && !Object.hasOwn(parsed.dependencies, manual)) prefix += `${manual} = { workspace = true }\n`;
  const after = prefix + begin + rendered + (rendered.length ? "\n" : "") + stop + tail;
  assert.equal(renderConversionDependenciesV1(row, after), rendered, row.package);
  if (before !== after) plan.set(path, { before, after });
}
const definitionPath = resolve(root, "📜️artifact-definition.json");
const before = readFileSync(definitionPath, "utf8");
const doc = JSON.parse(before);
const exports = authority.owners.map(row => {
  const definition = JSON.parse(readFileSync(resolve(root, row.owner, "📜️artifact-definition.json"), "utf8"));
  assert.equal(definition.id, "s.stdio." + definition.artifact);
  return { package: row.package, identity: definition.id };
});
doc.dependencies = selectSemioConversionDependenciesV1(authority.owners.map(row => row.package), exports);
const after = JSON.stringify(doc, null, 2) + "\n";
if (before !== after) plan.set(definitionPath, { before, after });
for (const [path, { before }] of plan) assert.equal(readFileSync(path, "utf8"), before, path);
for (const [path, { after }] of plan) {
  writeFileSync(path, after);
  console.log(path.replace(root + "/", ""));
}
