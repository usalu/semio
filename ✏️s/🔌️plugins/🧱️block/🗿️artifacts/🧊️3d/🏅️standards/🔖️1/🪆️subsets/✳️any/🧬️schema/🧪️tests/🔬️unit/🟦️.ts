import { expect, test } from "bun:test";
import cases from "./🔣️mesh-ids.json";

test("URL mesh IDs follow FNV-1a 64", () => {
  for (const row of cases) {
    let hash = 0xcbf29ce484222325n;
    for (const byte of new TextEncoder().encode(row.url)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
    expect(row.id).toBe(`mesh:${hash.toString(16).padStart(16, "0")}`);
    expect(row.id).toHaveLength(21);
  }
  expect(cases[0].id).not.toBe(cases[1].id);
  expect(cases[0].id).toBe(cases[3].id);
});
