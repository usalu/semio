import { expect, mock, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { normsReleaseRequestV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { rootNormsReleaseFreshCapabilitiesV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/📕️norms/🟦️.ts";
import { rootCommandFreshCapabilitiesV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts";
import { DevScript } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts";
import { SCRIPT_PROVIDERS_ENV } from "../../../../🧰️framework/🔨️modules/🏃️process/🔌️providers/🟦️.ts";
import { createScriptProcessEnvelope, readScriptPolicy, withScriptProcessEnvelope } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../.."), digest = "a".repeat(64);
const calls: unknown[][] = [];
mock.module(fileURLToPath(new URL("../../📜️release.ts", import.meta.url)), () => ({ runNormsRelease: async (...args: unknown[]) => { calls.push(args); } }));
const { NormsReleaseScriptV1 } = await import("../👷️owner.ts");
const { loadNormsReleaseOwnerV1 } = await import("../../📜️script.ts");

test("finite release selection agrees with schema and SQLite", () => {
  const { $schema: _schema, ...contract } = schema;
  const valid = new Ajv().compile(contract), db = new Database(":memory:");
  try {
    for (const row of cases) {
      const [stage, cut] = row.args, value = { stage, ...(cut === undefined ? {} : { sourceCutDigest: cut }) };
      const oracle = Boolean((db.query("select ?1 between 1 and 2 and (?2 = 'build-release-components' or ?3 is not null) as admitted").get(row.args.length, stage ?? "", cut ?? null) as { admitted: number }).admitted) && Boolean(valid(value));
      expect(oracle, row.name).toBe(row.accepted);
      expect(normsReleaseRequestV1(row.args) !== undefined, row.name).toBe(oracle);
    }
  } finally { db.close(); }
});

test("actual root Original is passed once and other selections refuse before the producer", async () => {
  const args = ["dev", "norms-release", "bundle-release", digest];
  const original = await rootNormsReleaseFreshCapabilitiesV1(root, args, {});
  expect(await rootCommandFreshCapabilitiesV1(root, args, {})).toEqual(original);
  expect(original?.arguments).toEqual(["repo", ...args]);
  expect(original?.buildMode).toBe("release");
  expect(await loadNormsReleaseOwnerV1()).toBe(NormsReleaseScriptV1);
  await expect(rootNormsReleaseFreshCapabilitiesV1(root, args, { SEMIO_BUILD_MODE: "prototype" })).rejects.toMatchObject({ code: "invalid", key: "birth.birth.norms-release-mode-required" });
  await expect(rootNormsReleaseFreshCapabilitiesV1(root, ["dev", "norms-release", "bundle-release"], {})).rejects.toMatchObject({ code: "usage", key: "birth.birth.norms-release-usage" });
  const envelope = createScriptProcessEnvelope(readScriptPolicy({ version: 1, owner: "norms-route-test", maximumElapsedMilliseconds: 0 }), original!, Date.now());
  await withScriptProcessEnvelope(envelope, async invocation => {
    const owner = new NormsReleaseScriptV1(resolve(root, "🏢️semio-tech/📕️norms"), root, invocation);
    await owner.run(args.slice(2));
    expect(calls).toHaveLength(1);
    expect(calls[0]![0]).toBe("bundle-release");
    expect(calls[0]![1]).toBe(digest);
    expect(calls[0]![3]).toBe(invocation);
    const saved = process.env[SCRIPT_PROVIDERS_ENV];
    try { await new DevScript(root, root, invocation).run(args.slice(1)); }
    finally { if (saved === undefined) delete process.env[SCRIPT_PROVIDERS_ENV]; else process.env[SCRIPT_PROVIDERS_ENV] = saved; }
    expect(calls).toHaveLength(2);
    expect(calls[1]![3]).toBe(invocation);
    await expect(owner.run(["assemble-release", digest])).rejects.toThrow();
    await expect(owner.run(["modules", digest])).rejects.toThrow("Usage");
    expect(calls).toHaveLength(2);
  });
});
