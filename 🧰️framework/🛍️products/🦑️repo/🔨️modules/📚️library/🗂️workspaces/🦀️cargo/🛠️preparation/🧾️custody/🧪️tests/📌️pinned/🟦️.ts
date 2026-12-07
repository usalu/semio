import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import fixture from "./🔣️.json" with { type: "json" };
import * as custody from "../../🟦️.ts";
import * as routing from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withImplementationPinV1 } from "../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import { concurrentEditOfV1, STALE_IMPLEMENTATION_CODE_V1 } from "../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";

const root = custody.cargoPreparationSourceRootV1(), path = resolve(import.meta.dirname, "🔣️.json");
const current = custody.cargoPreparationInputV1(root, path, "file"), changed = { ...current, sha256: "0".repeat(64) };

async function recheck(stage: string, pinned: boolean): Promise<Error | undefined> {
  const envelope = routing.createScriptProcessEnvelope({ version: 1, owner: "test:preparation-pinned", maximumElapsedMilliseconds: 10000 }, { workspaceRoot: root }, Date.now());
  return routing.withScriptProcessEnvelope(envelope, async original => {
    const stop = new AbortController(), control = routing.createIssuedResourceControlV1(original, "test:preparation-pinned", 5000, stop.signal);
    const phase = { leaseControl: control, signal: control.signal, advance: async () => {}, childBudget: () => 5000, childOptions: () => ({ signal: control.signal, output: { maximumBytes: 8192, maximumLines: 32 } }) };
    const source = stage === "source";
    const observation = { version: 1, root, sourceRoot: root, script: path, command: ["fixture"], sources: [source ? changed : current], resolverInputs: [], inputs: source ? [] : [changed], outputs: [], resolutions: [] };
    const run = () => custody.assertCargoPreparationObservationCurrentV1(observation, phase).then(() => undefined, error => error as Error);
    return pinned ? withImplementationPinV1(run) : run();
  });
}

/** 📌️ A pinned run keeps the preparation implementation it loaded: an edit of a recipe source reaches the next run, while an edit of a consumed input is still refused. */
test("pinned preparation custody leaves implementation edits to the next run", async () => {
  const sql = new Database(":memory:");
  try {
    for (const row of fixture.assertion) {
      const failure = await recheck(row.stage, row.pinned);
      const oracle = sql.query("SELECT NOT (?1 AND ?2 = 'source') AS refused").get(Number(row.pinned), row.stage) as { refused: number };
      expect(Boolean(oracle.refused), row.name).toBe(row.refused);
      if (!row.refused) { expect(failure, row.name).toBeUndefined(); continue; }
      expect(concurrentEditOfV1(failure), row.name).toMatchObject({ reason: "bytes", path: changed.path });
    }
  } finally { sql.close(); }
});

test("a pinned parent retries a child's implementation edit in place instead of restarting", async () => {
  const sql = new Database(":memory:");
  try {
    const wire = custody.cargoPreparationSourceEditDiagnosticV1(await recheck("source", false));
    expect(wire).toContain('"implementation":true');
    for (const row of fixture.childWire) {
      const read = () => custody.readCargoPreparationSourceEditV1({ status: 1, signal: null, stderr: wire!, stdout: "" }, root, root);
      const restored = await (row.parentPinned ? withImplementationPinV1(async () => read()) : read());
      const oracle = sql.query("SELECT CASE WHEN ?1 THEN 'edit' ELSE 'stale' END AS outcome").get(Number(row.parentPinned)) as { outcome: string };
      expect(oracle.outcome, row.name).toBe(row.outcome);
      if (row.outcome === "stale") expect(restored, row.name).toMatchObject({ code: STALE_IMPLEMENTATION_CODE_V1 });
      else expect(concurrentEditOfV1(restored), row.name).toMatchObject({ reason: "bytes", path: changed.path });
    }
  } finally { sql.close(); }
});
