import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import fixture from "./🧫️example-recall.json" with { type: "json" };
import { resolveBootQueryExampleId } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts";

const source = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx");
const before = "new URLSearchParams(window.location.search).has(\"example\")";
const after = "Boolean(new URLSearchParams(window.location.search).get(\"example\"))";
const evaluate = (expression: string, search: string): boolean => Function("window", `return ${expression}`)({ location: { search } });

test("staged recall predicate agrees with the real boot decoder", async () => {
  const text = await readFile(source, "utf8");
  expect(text.split(before)).toHaveLength(2);
  expect(evaluate(before, "?example=")).toBe(true);
  expect(evaluate(after, "?example=")).toBe(false);
  for (const row of fixture.cases) {
    expect(resolveBootQueryExampleId(row.search, undefined) ?? null).toBe(row.id);
    expect(evaluate(after, row.search)).toBe(row.locked);
  }
});
