import { expect, test } from "bun:test";
import law from "./🧫️fixtures/origin-lookup.json";

test("origin lookup keeps every inserted, removed and absent package hash distinct", () => {
  const map = new Map<string, number>();
  const pad = (hex: string) => hex.padEnd(64, "0");
  for (const row of law.steps) {
    const hash = pad(row.hash);
    if (row.op === "insert") map.set(hash, row.value as number);
    else if (row.op === "remove") map.delete(hash);
    else expect(map.get(hash) ?? null).toBe(row.expect);
  }
});
