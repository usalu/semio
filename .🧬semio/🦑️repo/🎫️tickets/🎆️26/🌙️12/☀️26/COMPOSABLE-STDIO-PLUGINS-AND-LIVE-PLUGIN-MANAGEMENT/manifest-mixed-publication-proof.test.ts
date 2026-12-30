import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { ActivationRegistry } from "@semio-tech/framework";
import { captureManifestPublicationBatchV1, createManifestPublication } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";
import cases from "./manifest-mixed-publication.cases.json";

const registry = () => new ActivationRegistry({
  shardClient: {} as never,
  defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 },
  maxResidentActors: 1,
});
const entry = (pluginId: string, moduleUrl: string) => ({ pluginId, moduleUrl, caps: [] });

test("publishes replacements and withdrawals in one exact activation transaction", () => {
  const db = new Database(":memory:");
  const decide = db.query("SELECT (?1 IS NULL AND NOT ?2) AS admit");
  try {
    for (const row of cases) {
      const active = registry();
      const swap = createManifestPublication(active, entry("swap", "old"));
      const withdraw = createManifestPublication(active, entry("withdraw", "old"));
      const candidate = createManifestPublication(active, entry("swap", "new"));
      swap.publish();
      withdraw.publish();
      active.registerManifest(entry("unrelated", "old"));
      const mixed = () => captureManifestPublicationBatchV1([candidate], [swap], [row.duplicate ? swap : withdraw]);
      if (row.duplicate) {
        expect(() => mixed().publish()).toThrow();
      } else {
        const batch = mixed();
        if (row.foreign) active.registerManifest(entry(row.foreign, "foreign"));
        if (row.publish) batch.publish();
        else expect(() => batch.publish()).toThrow();
      }
      expect(decide.get(row.foreign, Number(!!row.duplicate))).toEqual({ admit: Number(row.publish) });
      expect(active.manifestFor("swap")?.moduleUrl ?? null).toBe(row.swap);
      expect(active.manifestFor("withdraw")?.moduleUrl ?? null).toBe(row.withdraw);
      expect(active.manifestFor("unrelated")?.moduleUrl).toBe("old");
      if (row.publish) {
        expect(withdraw.published()).toBe(false);
        swap.release();
        withdraw.release();
        expect(candidate.published()).toBe(true);
      }
    }
  } finally {
    db.close();
  }
});

test("a removal-only transaction cannot withdraw an intervening replacement", () => {
  const active = registry();
  const first = createManifestPublication(active, entry("fixture", "first"));
  first.publish();
  const withdrawal = captureManifestPublicationBatchV1([], [], [first]);
  const second = createManifestPublication(active, entry("fixture", "second"));
  second.publish();
  expect(() => withdrawal.publish()).toThrow();
  expect(second.published()).toBe(true);
  captureManifestPublicationBatchV1([], [], [second]).publish();
  expect(active.manifestFor("fixture")).toBeUndefined();
  first.release();
  second.release();
});
