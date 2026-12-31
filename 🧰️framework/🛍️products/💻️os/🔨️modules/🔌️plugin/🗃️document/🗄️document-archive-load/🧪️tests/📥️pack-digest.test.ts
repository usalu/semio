import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "./📥️pack-digest.json";

test("the neutral pack digest vectors match an independent BLAKE3 implementation", () => {
  for (const row of fixture.cases) {
    const bytes = Uint8Array.from({ length: row.length }, (_, index) => (index * 73 + 19) % 256);
    expect([...blake3(bytes)]).toEqual(row.blake3);
  }
});
