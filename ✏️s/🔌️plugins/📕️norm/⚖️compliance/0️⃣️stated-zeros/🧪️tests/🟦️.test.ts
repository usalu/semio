/** 🧪️ The TypeScript stated zeros over the same cases as the Rust and Python twins. */
import { describe, expect, test } from "bun:test";
import cases from "../🧫️fixtures/🔣️.json";
import { absorbed, applied, followed, inverse, restated, statementFaults, zeroBasis } from "../🟦️";

describe("stated zeros", () => {
  for (const item of cases.basis) test(`basis ${item.id}`, () => expect<unknown>(zeroBasis(item.statements, cases.paths, item.entry, item.root)).toEqual(item.expected));
  for (const item of cases.faults) test(`faults ${item.id}`, () => expect<unknown>(statementFaults(item.statements, cases.paths, item.root)).toEqual(item.expected));
  for (const item of cases.followed) test(`followed ${item.id}`, () => expect(followed(item.statements, item.before, item.after)).toEqual(item.kept.map((index) => item.statements[index]!)));
  for (const item of cases.restated) test(`restated ${item.id}`, () => expect(restated(item.statements, item.held, item.before, item.after, item.renamed as [string, string] | null)).toEqual(item.expected));
  for (const item of cases.rows)
    test(`rows ${item.id}`, () => {
      expect(item.steps.reduce((held, step) => applied(step, held), item.base)).toEqual(item.expected);
      const together = item.steps.reduce(absorbed);
      expect(applied(together, item.base)).toEqual(item.expected);
      expect(applied(inverse(together, item.base), item.expected)).toEqual(item.base);
    });
});
