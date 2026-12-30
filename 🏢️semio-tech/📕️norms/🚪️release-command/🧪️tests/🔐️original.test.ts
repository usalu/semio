import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { runNormsRelease } from "../../📜️release.ts";
import { rootNormsReleaseFreshCapabilitiesV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/📕️norms/🟦️.ts";
import { createScriptProcessEnvelope, readScriptPolicy, withScriptProcessEnvelope } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("the actual release owner rejects a different issued Original before work", async () => {
  const root = resolve(import.meta.dirname, "../../../.."), digest = "a".repeat(64), args = ["dev", "norms-release", "bundle-release", digest];
  const original = await rootNormsReleaseFreshCapabilitiesV1(root, args, {});
  const envelope = createScriptProcessEnvelope(readScriptPolicy({ version: 1, owner: "norms-release-original-test", maximumElapsedMilliseconds: 0 }), original!, Date.now());
  await withScriptProcessEnvelope(envelope, async invocation => {
    await expect(runNormsRelease("assemble-release", digest, "/unused", invocation)).rejects.toThrow();
    await expect(runNormsRelease("modules", digest, "/unused", invocation)).rejects.toThrow("Exact Norms release stage required");
    await expect(runNormsRelease("bundle-release", "invalid", "/unused", invocation)).rejects.toThrow("Usage");
  });
});
