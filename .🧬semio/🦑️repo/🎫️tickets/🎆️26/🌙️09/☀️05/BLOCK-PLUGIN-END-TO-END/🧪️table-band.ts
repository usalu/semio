import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { z } from "zod";

const axis = z.object({ fixed: z.number().int().nonnegative(), offset: z.number().int().nonnegative(), materialized: z.number().int().nonnegative(), total: z.number().int().nonnegative() });
const fixture = z.object({ width: z.number(), cases: z.array(axis.extend({ logical: z.array(z.number()) })), invalid: z.array(axis) }).parse(JSON.parse(await readFile(new URL("./🧪️table-band.json", import.meta.url), "utf8")));
const binary = new URL("./🗑️generated/table-band", import.meta.url).pathname;
for (const row of [...fixture.cases, ...fixture.invalid]) {
  const result = spawnSync(binary, [row.fixed, row.offset, row.materialized, row.total].map(String), { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  const expected = "logical" in row ? `${fixture.width}|${JSON.stringify(row.logical).replaceAll(",", ", ")}|${JSON.stringify(row.logical.map((_, index) => index)).replaceAll(",", ", ")}` : "invalid";
  assert.equal(result.stdout.trim(), expected);
}
