import { expect, test } from "bun:test";
import fixture from "./🧫️artifact-freshness.json";
import { activationReceiptArtifactsCurrentV1 } from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";

for (const row of fixture.cases) {
  test(row.id, async () => {
    const current = row.current as Record<string, string>;
    expect(await activationReceiptArtifactsCurrentV1(row.receipt, row.support ?? fixture.support, async id => current[id]!)).toBe(!row.shouldActivate);
  });
}
