import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { ClosedTargetReads, linkedReadRefusalText, type LinkedTargetStore, type PersistedTargetHead } from "../🟦️.ts";
import policy from "../🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const settle = async (): Promise<void> => {
  for (let turn = 0; turn < 8; turn++) await new Promise((resolve) => setTimeout(resolve, 0));
};

/** 🪟️ Replays every language-neutral closed-target case and checks the catalogue with a third-party validator. */
export async function verifyClosedTargetReads(): Promise<void> {
  const Ajv = createRequire(import.meta.url)("ajv/dist/2020.js").default;
  assert.ok(new Ajv().validate(schema, policy));
  for (const row of fixture.cases) {
    const opened: string[] = [];
    const closed: string[] = [];
    const gates = new Map<string, () => void>();
    const present = ({ revision, bytes }: { revision: string; bytes: number[] }): PersistedTargetHead => ({
      state: "present",
      dialect: fixture.dialect,
      revision,
      open: async () => {
        opened.push(revision);
        return {
          read: () => new Promise<Uint8Array>((resolve) => gates.set(revision, () => resolve(Uint8Array.from(bytes)))),
          close: () => void closed.push(revision),
        };
      },
    });
    let head: PersistedTargetHead = row.head === "first" ? present(fixture.first) : { state: row.head as "deleted" | "absent" };
    const store: LinkedTargetStore = { head: async () => head };
    const reads = new ClosedTargetReads(store, policy.maximumActors);
    const readers = new Map<string, AbortController>();
    const results: Record<string, string> = {};
    for (const [verb, name] of row.steps as [string, string][]) {
      if (verb === "read") {
        const abort = new AbortController();
        readers.set(name, abort);
        const dialect = row.wanted ? { ...fixture.dialect, standard: row.wanted } : fixture.dialect;
        void reads.read({ spaceId: fixture.spaceId, artifactId: fixture.artifactId, dialect, checkpointId: null }, { signal: abort.signal, progress: () => {} }).then(
          (bytes) => {
            const match = [fixture.first, fixture.second].find((entry) => entry.bytes.join() === bytes.join());
            results[name] = match?.revision ?? "foreign";
            bytes.fill(0);
          },
          (error: Error) => void (results[name] = error.message),
        );
      } else if (verb === "cancel") readers.get(name)!.abort();
      else if (verb === "edit") head = present(fixture.second);
      else gates.get(name)!();
      await settle();
    }
    assert.deepEqual({ results, opened, closed }, { results: row.results, opened: row.opened, closed: row.closed }, row.name);
    for (const result of Object.values(results)) {
      if (result.startsWith("link-read.")) assert.ok(linkedReadRefusalText(result, "en") && linkedReadRefusalText(result, "de"), result);
    }
  }
}
