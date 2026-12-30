import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { ActivationRegistry } from "@semio-tech/framework";
import { captureManifestPublicationBatchV1, createManifestPublication } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";
import cases from "./react-manifest-predecessor.cases.json" with { type: "json" };

const database = new Database(":memory:");
const oracle = database.query<{ accepted: number }, [string | null, string, string | null]>(
  "select coalesce(?3, ?1) is case ?2 when 'absent' then null when 'owned' then 'before' else ?1 end accepted",
);
const entry = (pluginId: string, moduleUrl: string) => ({ pluginId, moduleUrl, caps: [] });
try {
  for (const row of cases) {
    const registry = new ActivationRegistry({ shardClient: {} as never, defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
    const companion = createManifestPublication(registry, entry("companion", "original"));
    companion.publish();
    const previous = row.prior === null ? undefined : createManifestPublication(registry, entry("candidate", row.prior));
    previous?.publish();
    const next = createManifestPublication(registry, entry("candidate", "replacement"));
    const nextCompanion = createManifestPublication(registry, entry("companion", "companion-replacement"));
    const claims = row.explicit === "snapshot" ? undefined : [companion, row.explicit === "owned" ? previous : undefined];
    const batch = captureManifestPublicationBatchV1([nextCompanion, next], claims);
    if (row.racing !== null) registry.registerManifest(entry("candidate", row.racing));
    const accepted = Boolean(oracle.get(row.prior, row.explicit, row.racing)?.accepted);
    assert.equal(accepted, row.accepted, row.name);
    if (accepted) assert.doesNotThrow(() => batch.publish(), row.name);
    else assert.throws(() => batch.publish(), row.name);
    assert.equal(registry.manifestFor("candidate")?.moduleUrl ?? null, accepted ? "replacement" : row.racing ?? row.prior, row.name);
    assert.equal(registry.manifestFor("companion")?.moduleUrl, accepted ? "companion-replacement" : "original", row.name);
  }
  console.log("The real activation registry matched seven manifest predecessor cases against SQLite");
} finally { database.close(); }
