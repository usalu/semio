/** 🧭 Checks the shared page boundary conditions against an independent ordered-list model. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import lodash from "lodash";

const owner = join(process.cwd(), "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const read = file => readFile(join(owner, file), "utf8");
const [law, command, menu, notices] = await Promise.all([
  read("🧪️tests/🔬️unit/page-menu-boundaries.json").then(JSON.parse),
  read("🎮️commands/🗃️arrange-page/🦀️.rs"),
  read("📋️ui-values-and-context-menus/🦀️.rs"),
  read("🎮️commands/🚫️faults/🦀️.rs"),
]);

const sharedRule = command.match(/pub fn operation_refusal\([^\n]*\{\n([\s\S]*?)\n\}/u)?.[1];
const menuUsesRule = menu.includes("arrange_page::operation_refusal(value, page_index, doc.pages.len())");
const rules = new Map(Array.from(sharedRule?.matchAll(/"([^"]+)" if ([^\n]+) => Some\(([A-Z_]+)\),/gu) ?? [],
  ([, operation, predicate, code]) => [operation, { valid: Function("at", "count", "return " + predicate.replaceAll("==", "===")), code }]));
const expectedDisabled = ({ pageCount, index }) => {
  const pages = lodash.range(pageCount);
  const pivot = pages[index];
  const before = lodash.takeWhile(pages, page => page !== pivot);
  const after = lodash.dropWhile(pages, page => page !== pivot).slice(1);
  return [
    ...(!before.length && !after.length ? ["delete"] : []),
    ...(!before.length ? ["move-up"] : []),
    ...(!after.length ? ["move-down"] : []),
  ];
};
for (const row of law.cases) {
  const observed = law.operations.filter(operation => menuUsesRule && rules.get(operation)?.valid(row.index, row.pageCount));
  assert.deepEqual(expectedDisabled(row), row.disabled, "independent adjacent-page model");
  assert.deepEqual(observed, row.disabled, "live page menu boundary " + JSON.stringify(row));
  for (const operation of observed) {
    const actual = notices.match(new RegExp(`pub const ${rules.get(operation).code}: .*?code: "([^"]+)", token: "[^"]+", en: "([^"]+)", de: "([^"]+)"`, "u"));
    const { code, en, de } = law.reasons[operation];
    assert.deepEqual(actual?.slice(1), [code, en, de]);
  }
}
assert.ok(command.includes("operation_refusal(&payload.operation, at, document.pages.len())"));
assert.ok(menu.includes('refusal.is_some())'));
assert.ok(menu.includes('item.reason = refusal.map(|notice| if is_de { notice.de } else { notice.en }).map(str::to_owned);'));
console.log("Six page-list boundary cases agree with Lodash. Disabled operations share the reducer guard and English/German reasons.");
