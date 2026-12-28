import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { z } from "zod";
import { appContributionCommandV1, contributionCommandArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";

const schema = z.array(z.object({ commands: z.array(z.object({ id: z.string(), args: z.array(z.object({ id: z.string() })).optional() })), pack: z.string(), id: z.string().nullable(), arguments: z.record(z.string(), z.unknown()).nullable() }));
const cases = schema.parse(JSON.parse(await readFile(new URL("./🧪️contribution-command.json", import.meta.url), "utf8")));
for (const row of cases) {
  const command = appContributionCommandV1({ commands: row.commands } as never);
  assert.equal(command?.id ?? null, row.id);
  if (command) {
    const actual = contributionCommandArgumentsV1(command, row.pack);
    assert.deepEqual(actual, row.arguments);
    if ("entries" in actual) assert.deepEqual(actual.entries, z.array(z.unknown()).parse(JSON.parse(row.pack)));
  }
}
