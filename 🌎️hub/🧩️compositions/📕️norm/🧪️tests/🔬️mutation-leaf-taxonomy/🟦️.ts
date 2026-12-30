/** 🧭️ The mutation leaf taxonomy reads leaves whose `MutationKind` a macro declares, and the committed file is what the sources say.
 * @see ../🔬️rust-package-commands/🟦️.ts */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { taxonomy } from "../🔬️rust-package-commands/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const repoRoot = resolve(import.meta.dirname, "../../../../..");
const committed = join(repoRoot, "✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json");
const actual = taxonomy(repoRoot);

test("the six macro-declared tank shell events are rows with the identity their macro invocation states", () => {
  const sources = new Set(fixture.macroDeclared.map((row) => row.source));
  expect(actual.rows.filter((row) => sources.has(row.source)).map(({ source, aggregateVariant, record, type, kind, verb, entity }) => ({ source, aggregateVariant, record, type, kind, verb, entity }))).toEqual(fixture.macroDeclared);
});

test("the committed taxonomy is byte for byte what the generator writes", () => {
  expect(`${JSON.stringify(actual, null, 2)}\n`).toBe(readFileSync(committed, "utf8"));
});
