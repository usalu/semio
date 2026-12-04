import { generate } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/📌️pins/📜️.ts";
import { createHash } from "node:crypto";

const root = new URL("../../../../../../../", import.meta.url);
const existing = Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/📌️pins/📋️.json", root));
const text = await existing.text();
const previous = JSON.parse(text);
const current = await generate();
const index = rows => new Map(rows.map(row => [row.path ?? row.package, row]));
const changes = (before, after) => {
  const first = index(before);
  const second = index(after);
  return [...new Set([...first.keys(), ...second.keys()])]
    .filter(path => JSON.stringify(first.get(path)) !== JSON.stringify(second.get(path)))
    .map(path => ({ path, change: first.has(path) ? second.has(path) ? "modified" : "removed" : "added" }));
};
const rendered = JSON.stringify(current, null, 2) + "\n";
const rows = value => index([...value.remaining, ...value.crates.flatMap(crate => crate.closure)]);
const mismatched = changes([...rows(previous).values()], [...rows(current).values()]);
const classifications = {};
for (const { path, change } of mismatched) {
  const raw = await Bun.file(new URL(path, root)).text();
  const canonical = raw.replaceAll("\r\n", "\n");
  const sha = createHash("sha256").update(canonical).digest("hex");
  const reason = sha === rows(previous).get(path)?.sha256 ? "line endings" : change;
  classifications[reason] = (classifications[reason] ?? 0) + 1;
}
await Bun.write(new URL("./🗑️generated/child-group-pins-current.json", import.meta.url), rendered);
console.log(JSON.stringify({
  exact: text === rendered,
  normalized: text.replaceAll("\r\n", "\n") === rendered,
  old: { laws: previous.uniqueObligations, assertions: previous.assertions },
  current: { laws: current.uniqueObligations, assertions: current.assertions },
  classifications,
  crates: changes(previous.crates, current.crates),
  mounted: changes(previous.remaining, current.remaining),
}, null, 2));
