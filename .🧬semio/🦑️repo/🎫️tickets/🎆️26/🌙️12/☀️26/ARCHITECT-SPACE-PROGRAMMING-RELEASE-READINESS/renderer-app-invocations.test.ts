import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import fixtures from "./renderer-app-invocations.json" with { type: "json" };

const { appCommandInvocation, encodeAppCommandInvocation } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts"));
test("typed and JSON contribution commands use the same mounted app address", () => {
  const oracle = new Database(":memory:");
  try {
    const expected = oracle.query(`select json_object(
      'address', json_object('owner', json_object('app', json_object('pluginId', ?1, 'appId', ?2)), 'commandId', ?3),
      'arguments', json(?4)
    ) as wire`);
    for (const fixture of fixtures) {
      const row = expected.get(fixture.plugin, fixture.app, fixture.command, JSON.stringify(fixture.arguments)) as { wire: string };
      const target = { id: fixture.app };
      const invocation = appCommandInvocation(fixture.plugin, target, fixture.command, fixture.arguments);
      const encoded = encodeAppCommandInvocation(fixture.plugin, target, fixture.command, fixture.arguments);
      expect(invocation).toEqual(JSON.parse(row.wire));
      expect(encoded).toBe(row.wire);
      expect(invocation.arguments).not.toBe(fixture.arguments);
    }
  } finally { oracle.close(); }
});
