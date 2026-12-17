import { expect, test } from "bun:test";
import { resolve } from "node:path";

const { default: adapter } = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🕰️stale-sample/🟦️.ts"));

for (const [name, scenario] of Object.entries(adapter.scenarios) as [string, { subject: () => Promise<unknown> }][]) {
  test(name, async () => {
    expect(await scenario.subject()).toEqual({ projection: true });
  });
}
