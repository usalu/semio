import { expect, test } from "bun:test";
import { parseBrowserActorNaturalSourceStepV1 } from "../natural-source.ts";
import fixture from "./natural-source-cases.json";

type Case = {
  seq?: string; first?: number; extent?: number; lengths?: number[];
  cursor?: { pageCount?: number; commandCount?: number; commandIndex?: number; itemCount?: number }; generation?: string; lastGeneration?: string; lastExtent?: number;
};

function step(row: Case) {
  const { seq = "7", extent = fixture.valid.extent, first = fixture.valid.first, lengths = fixture.valid.lengths } = row;
  return { kind: "natural-source", seq, events: [], pages: lengths.map((length, index) => ({
    cursor: {
      owner: 0n, generation: BigInt(index && row.lastGeneration !== undefined ? row.lastGeneration : row.generation ?? "1"),
      commandIndex: 0, commandCount: 1, instance: 0, seq: BigInt(seq), kind: 241,
      pageIndex: first + index, pageCount: lengths.length, itemCount: 1,
      metadata: index && row.lastExtent !== undefined ? row.lastExtent : extent,
      ...row.cursor,
    },
    bytes: new Uint8Array(length),
  })) };
}

test("a natural source crossing can carry an exact full page and final byte", () => {
  const valid = step(fixture.valid);
  expect(parseBrowserActorNaturalSourceStepV1(valid)).toEqual(valid);
});
for (const row of fixture.invalid) test(`natural source rejects ${row.name}`, () => {
  expect(() => parseBrowserActorNaturalSourceStepV1(step(row))).toThrow("browser-actor-natural-source: invalid step");
});
