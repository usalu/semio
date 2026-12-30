import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const fixture = JSON.parse(await readFile(new URL("./layer-linetype-panel-contract.json", import.meta.url), "utf8"));
const { records, ceiling } = fixture;
const handles = new Set(records.map(record => record.handle));
const decimal = value => typeof value === "string" && /^(0|[1-9][0-9]*)$/.test(value) && BigInt(value) <= 18446744073709551615n;
function project(current, page) {
  const unknown = !handles.has(current);
  const pages = Math.ceil(records.length / (ceiling - 1));
  const index = Math.min(Math.max(0, page), pages - 1);
  const chunk = records.slice(index * (ceiling - 1), (index + 1) * (ceiling - 1)).map(record => record.handle);
  if (!unknown && !chunk.includes(current)) chunk.push(current);
  else if (!unknown && chunk.length < ceiling) {
    const next = records[index * (ceiling - 1) + chunk.length]?.handle;
    if (next && !chunk.includes(next)) chunk.push(next);
  }
  return {options:chunk, selected:unknown ? "" : current, unknown};
}
function catalog(value) {
  if (typeof value === "number") return Number.isSafeInteger(value) && value >= 0 ? String(value) : undefined;
  if (typeof value !== "string" || !/^[0-9]+$/.test(value)) return undefined;
  const number = BigInt(value);
  return number <= 18446744073709551615n ? String(number) : undefined;
}
function action(current, args) {
  if (args === null) return "cancel";
  if (catalog(args.layer) === undefined) return "reject";
  const explicit = args.linetype === undefined ? undefined : catalog(args.linetype);
  const choice = args.value === undefined ? undefined : decimal(args.value) ? args.value : undefined;
  if ((args.linetype !== undefined && explicit === undefined) || (args.value !== undefined && choice === undefined)) return "reject";
  if (explicit !== undefined && choice !== undefined && explicit !== choice) return "reject";
  const chosen = explicit ?? choice;
  if (chosen === undefined || !handles.has(chosen)) return "reject";
  return chosen === current ? "unchanged" : "change";
}

assert.ok(ceiling > 1);
for (const row of fixture.cases) {
  const actual = project(row.current, row.page);
  assert.deepEqual(actual, row.expected, row.name);
  assert.ok(actual.options.length <= ceiling, row.name);
}
for (const row of fixture.actions) assert.equal(action(row.current, row.args), row.result, row.name);
assert.deepEqual(Object.keys(fixture.locales).sort(), ["de", "en"]);
for (const locale of Object.values(fixture.locales)) assert.ok(locale.label && locale.unknown);
const many = Array.from({length: 1033}, (_, index) => String(index + 1));
const seen = new Set();
const limit = 32, stride = limit - 1, current = many.at(-1);
for (let page = 0; page < Math.ceil(many.length / stride); page += 1) {
  const chunk = many.slice(page * stride, (page + 1) * stride);
  const options = chunk.includes(current) ? chunk : [...chunk, current];
  assert.ok(options.length <= limit);
  assert.ok(options.includes(current));
  for (const handle of chunk) seen.add(handle);
}
assert.deepEqual([...seen], many);
console.log(`Proposed layer linetype contract: ${fixture.cases.length} projections, ${fixture.actions.length} actions, 2 locales, ${many.length} reachable records`);
