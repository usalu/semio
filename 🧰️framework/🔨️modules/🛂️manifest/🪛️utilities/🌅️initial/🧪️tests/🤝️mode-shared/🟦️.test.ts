import { describe, expect, it } from "vitest";
import { modeUtilityWrites, type ModeUtilityMemory } from "../../🟦️.ts";
import law from "../🧫️fixtures/🤝️mode-shared.json" with { type: "json" };

describe("mode-shared utilities", () => {
  it("follows the language-neutral window sequence", () => {
    const held: Record<string, string | null> = {};
    let memory: ModeUtilityMemory | null = null;
    for (const step of law.steps) {
      Object.assign(held, step.set);
      const result = modeUtilityWrites({ owner: "one", modeId: step.mode, modeIds: law.modeIds, windows: law.windows, kinds: law.kinds, utilities: law.utilities, activeUtilityByWindowId: held }, memory);
      for (const { windowId, utilityId } of result.writes) held[windowId] = utilityId;
      memory = result.memory;
      expect({ model: held.model ?? null, uv: held.uv ?? null }, step.id).toEqual(step.held);
    }
  });
});
