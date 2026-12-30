import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { Database } from "bun:sqlite";
import { APP_CHANNEL_VERSION, encodePackValue } from "@semio-tech/framework-os";
import { trustedBootstrapCommittedClaimsV1, trustedBootstrapPreflightSelectionV1, trustedBootstrapSelectPackages } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import cases from "./hub-bootstrap-descriptor-pair.cases.json" with { type: "json" };

const root = await mkdtemp(join(import.meta.dirname, "🗑️generated", "hp-"));
const database = new Database(":memory:");
const query = database.query<{ accepted: number }, [number, number, string, string, string]>(
  "select (?1 and ?2 and ?3 = 'stdio' and json(?4) = json(?5)) accepted",
);
const cratePath = "fixture/📦️packages/🦀️rust";
const registry = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json");
const selected = trustedBootstrapSelectPackages("stdio");
const jsonPath = join(root, "fixture", "🔣️.json");
const packPath = join(root, "fixture", "🛂️.descriptor.semio");
const descriptor = (identity: string, tags: string[] | null) => ({
  descriptorVersion: 1, packageId: "semio:" + identity, role: "plugin",
  manifest: { pluginId: identity, label: { native: { en: "Fixture", de: "Fixture" }, reuse: { en: "Fixture", de: "Fixture" } }, version: "1.0.0", ...(tags === null ? {} : { tags }), apps: [], examples: [] },
  execution: "isolated", executionProtocol: { appChannelVersion: APP_CHANNEL_VERSION }, quotas: {}, contributions: {},
});
try {
  await mkdir(join(root, cratePath), { recursive: true });
  await mkdir(dirname(registry), { recursive: true });
  await writeFile(registry, JSON.stringify([{ pluginId: "stdio", cratePath }]));
  const codecFixture = selected[0]?.linkedCodecRegistry;
  assert(codecFixture);
  await mkdir(dirname(join(root, codecFixture)), { recursive: true });
  await writeFile(join(root, codecFixture), "[]");
  for (const row of cases) {
    const identity = "identity" in row ? row.identity : "stdio";
    const jsonPresent = !("jsonMissing" in row && row.jsonMissing);
    const packPresent = !("packedMissing" in row && row.packedMissing);
    await Promise.all([
      jsonPresent ? writeFile(jsonPath, JSON.stringify(descriptor(identity, row.jsonTags))) : rm(jsonPath, { force: true }),
      packPresent ? writeFile(packPath, encodePackValue(descriptor(identity, row.packedTags))) : rm(packPath, { force: true }),
    ]);
    const read = () => trustedBootstrapCommittedClaimsV1(root, selected);
    const preflight = () => trustedBootstrapPreflightSelectionV1(root, selected);
    if (row.accepted) {
      assert.equal(read()[0]?.claims.identity.pluginId, "stdio", row.name);
      assert.doesNotThrow(preflight, row.name);
    } else {
      assert.throws(read, /committed stdio descriptor refused/, row.name);
      assert.throws(preflight, /committed stdio descriptor refused/, row.name);
    }
    assert.equal(Boolean(query.get(Number(jsonPresent), Number(packPresent), identity, JSON.stringify(row.jsonTags), JSON.stringify(row.packedTags))?.accepted), row.accepted, row.name);
  }
  console.log("The actual Hub bootstrap claims reader matched " + cases.length + " descriptor-pair cases against SQLite");
} finally {
  database.close();
  await rm(root, { force: true, recursive: true });
}
