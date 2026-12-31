import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes, equalDocumentArchives } from "@semio-tech/framework/wire-contracts";
import { importOutcomeV1 } from "./🟦️.ts";
import cases from "./🔣️.json";
import archiveCases from "./archive-cases.json";

const bytes = (value: number[] | undefined) => value === undefined ? undefined : ({parent_pack: Uint8Array.from(value), parent_spr: [], members: []});
for (const row of cases) test(row.name, async () => {
  const before = bytes(row.before), after = bytes(row.after);
  let current = before;
  const landings = row.landed.map(landed => new Promise<boolean>(settle => setTimeout(() => { if (landed) current = after; settle(landed); }, 1)));
  const outcome = await importOutcomeV1(landings, before, async () => current, () => row.ownedFeedback === true);
  expect(String(outcome)).toBe(row.outcome);
  if (before && current) expect(Buffer.compare(encodeDocumentArchiveBytes(before), encodeDocumentArchiveBytes(current)) !== 0).toBe(outcome === "changed");
});

for (const row of archiveCases) test(`canonical archive: ${row.name}`, () => {
  const expected = Buffer.compare(encodeDocumentArchiveBytes(row.left), encodeDocumentArchiveBytes(row.right)) === 0;
  expect(equalDocumentArchives(row.left, row.right)).toBe(expected);
  expect(expected).toBe(row.equal);
});

test("archive authority is checked even when the other archive differs", () => {
  const entry = archiveCases[0]!.left.members[0]!;
  const invalid = {parent_pack: [], parent_spr: [], members: Array(1025).fill(entry)};
  const other = {parent_pack: [1], parent_spr: [], members: []};
  expect(() => encodeDocumentArchiveBytes(invalid)).toThrow();
  expect(() => equalDocumentArchives(other, invalid)).toThrow();
});
