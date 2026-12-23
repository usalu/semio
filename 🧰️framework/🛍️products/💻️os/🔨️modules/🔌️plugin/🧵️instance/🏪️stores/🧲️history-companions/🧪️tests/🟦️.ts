import { describe, expect, test } from "bun:test";
import { produceWithPatches, applyPatches, enablePatches } from "immer";
import { HistoryCompanions } from "../🟦️";
import fixtures from "./🧫️fixtures/🔣️.json";

type Step = { record?: string; value?: string; set?: string; applied?: string[]; expect?: string };

function run(steps: readonly Step[]): void {
  const ledger = new HistoryCompanions();
  let config: Record<string, unknown> = { ...fixtures.initial };
  const known: string[] = [];
  for (const step of steps) {
    if (step.record) {
      const write = { field: "selection", value: step.value };
      ledger.record(step.record, config, [write]);
      config = { ...config, selection: step.value };
      if (!known.includes(step.record)) known.push(step.record);
    } else if (step.set) {
      config = { ...config, selection: step.set };
    } else {
      for (let writes = ledger.next(config, (id) => step.applied!.includes(id)); writes; writes = ledger.next(config, (id) => step.applied!.includes(id))) {
        for (const write of writes) config = { ...config, [write.field]: write.value };
      }
      expect(config.selection).toBe(step.expect);
    }
  }
}

describe("history companions", () => {
  for (const entry of fixtures.cases) test(entry.name, () => run(entry.steps as Step[]));

  test("matches immer inverse patches for a linear undo", () => {
    enablePatches();
    const [after, , inverse] = produceWithPatches(fixtures.initial, (draft) => void (draft.selection = "b"));
    const ledger = new HistoryCompanions();
    ledger.record("e1", fixtures.initial, [{ field: "selection", value: "b" }]);
    const [write] = ledger.next(after, () => false)!;
    expect({ ...after, [write.field]: write.value }).toEqual(applyPatches(after, inverse));
  });
});
