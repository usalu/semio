import { expect, test } from "bun:test";
import { posix } from "node:path";
import { distributionSourceName } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("a bundled source keeps one checkout name, also behind the managed dependency store", () => {
  for (const row of fixture.sources) {
    const name = distributionSourceName(fixture.repoRoot, fixture.playDir, row.source);
    expect(name, row.source).toBe(row.name);
    if (!row.source.startsWith("\0") && !row.source.includes("/.cache/b/d/")) expect(name).toBe(posix.relative(fixture.repoRoot, posix.resolve(fixture.playDir, row.source)));
  }
});
