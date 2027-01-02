import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { inflateSync } from "fflate";

test("the neutral fixed block agrees with the independent DEFLATE decoder", async () => {
  const rule = await readFile(new URL("./fixed-deflate.txt", import.meta.url), "utf8");
  const [expected, hex] = rule.trimEnd().split("\n");
  expect(rule).toMatch(/^[ -~]+\n(?:[0-9a-f]{2})+\n$/u);
  const bytes = Buffer.from(hex, "hex");
  expect(bytes[0]! & 7).toBe(3);
  expect(new TextDecoder().decode(inflateSync(bytes))).toBe(expected);
});
