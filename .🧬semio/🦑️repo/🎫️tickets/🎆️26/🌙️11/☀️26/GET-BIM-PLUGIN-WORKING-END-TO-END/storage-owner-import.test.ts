import { expect, test } from "bun:test";
import { resolve } from "node:path";

test("the live storage opener can load its host admission owner", async () => {
  const owner = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"));
  expect(typeof owner.requireRepositoryPartitionFitsHostV1).toBe("function");
});
