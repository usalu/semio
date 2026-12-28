import { expect, test } from "vitest";
import { uniqueProgramDocumentV1 } from "../../document-owner.ts";
import fixture from "./🔣️.json";

for (const row of fixture.cases) {
  test(row.name, () => {
    const entries = row.indices.map(index => fixture.entries[index]!);
    const expected = entries.find(entry => entry.id === row.expected) ?? null;
    expect(uniqueProgramDocumentV1(new Set(entries), fixture.owner)).toBe(expected);
  });
}
