import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

test("the neutral decode grants agree with independent minimum validation", async () => {
  const grant = new Ajv({ $data: true, strict: true }).compile({
    type: "object",
    required: ["depth", "work", "requiredDepth", "requiredWork"],
    properties: {
      depth: { type: "integer", minimum: { $data: "1/requiredDepth" } },
      work: { type: "integer", minimum: { $data: "1/requiredWork" } },
      requiredDepth: { type: "integer", minimum: 1 },
      requiredWork: { type: "integer", minimum: 1 },
    },
  });
  const matrix = await readFile(new URL("./decode-grants.txt", import.meta.url), "utf8");
  expect(matrix).toMatch(/^(?:[0-9]+ [0-9]+ [01]\n)+$/u);
  for (const row of matrix.trimEnd().split("\n")) {
    const [depth, work, steps] = row.split(" ").map(Number);
    expect(grant({ depth, work, requiredDepth: 5, requiredWork: 51 })).toBe(steps === 1);
  }
});
