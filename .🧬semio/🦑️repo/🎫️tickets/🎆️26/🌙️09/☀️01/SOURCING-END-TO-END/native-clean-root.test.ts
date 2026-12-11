import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { join } from "node:path";
import cases from "./native-clean-root-cases.json" with { type: "json" };
import { requireCachePruneRequestV1, requirePreservationRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/♻️admission.ts";
import { createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import registry from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🧬️schema/🔣️.json" with { type: "json" };

test("root cleanup route requires its actual issued checkout and exact request", async () => {
  const validate = new Ajv({ strict: false }).compile(schema); expect(validate(registry)).toBe(true);
  const row = registry.commands.find(command => command.id === "cleanup-preservations");
  expect(row?.requires).toBe("none");
  const root = process.cwd(), db = new Database(":memory:");
  const envelope = createScriptProcessEnvelope({ version: 1, owner: "cleanup-admission-test", maximumElapsedMilliseconds: 10_000 }, { workspaceRoot: root }, Date.now());
  await withScriptProcessEnvelope(envelope, async original => {
    for (const item of cases.cases) {
      const target = item.root === "same" ? root : join(root, "foreign");
      const expected = Boolean(db.query("select ? = 'same' and ? = 0").values(item.root, item.args.length)[0]?.[0]);
      expect(expected).toBe(item.accept);
      const run = () => requirePreservationRequestV1(original, target, item.args);
      if (expected) expect(run).not.toThrow(); else expect(run).toThrow();
    }
    expect(() => requirePreservationRequestV1({ ...original } as never, root, [])).toThrow();
  });
  db.close();
});

test("managed cleanup prune accepts only its exact old cache request", async () => {
  const row = registry.commands.find(command => command.id === "cleanup-cache-prune");
  expect(row?.requires).toBe("none");
  const root = process.cwd(), db = new Database(":memory:");
  try {
    const envelope = createScriptProcessEnvelope({ version: 1, owner: "cleanup-prune-test", maximumElapsedMilliseconds: 10_000 }, { workspaceRoot: root }, Date.now());
    await withScriptProcessEnvelope(envelope, async original => {
      for (const item of cases.cachePrune) {
        const target = item.root === "same" ? root : join(root, "foreign");
        const expected = Boolean(db.query("select ?='same' and ? in ('[]','[\"--dry-run\"]')").values(item.root, JSON.stringify(item.args))[0]?.[0]);
        expect(expected).toBe(item.accept);
        const run = () => requireCachePruneRequestV1(original, target, item.args);
        if (expected) expect(run).not.toThrow(); else expect(run).toThrow();
      }
      expect(() => requireCachePruneRequestV1({ ...original } as never, root, ["--dry-run"])).toThrow();
    });
  } finally { db.close(); }
});
