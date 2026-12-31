/** 🧪️ Recovery verifies actual recursive archive member identities. */
import { expect, test } from "bun:test";
import { documentLoadedWholeV1 } from "../🟦️.ts";
import fixture from "./🔣️members.json";

for (const row of fixture.cases) {
  test(row.id, () => {
    const held = row.held === null ? null : { members: row.held.map(index => fixture.members[index]!) };
    expect(documentLoadedWholeV1({ members: fixture.saved.map(index => fixture.members[index]!) }, held)).toBe(row.complete);
  });
}
