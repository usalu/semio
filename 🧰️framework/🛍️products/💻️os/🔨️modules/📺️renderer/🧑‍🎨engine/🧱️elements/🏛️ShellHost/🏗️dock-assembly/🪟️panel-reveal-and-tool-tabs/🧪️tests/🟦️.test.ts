/** 🧪️ Verifies agent panel addresses against neutral cases and an independent equality oracle. */
import { describe, expect, test } from "vitest";
import equal from "fast-deep-equal";
import { agentPanelPathMatchesV1 } from "../🧭️agent-panel-path.ts";
import cases from "./🧫️agent-panel-path.json";

describe("agent panel path", () => {
  for (const entry of cases) test(JSON.stringify(entry), () => {
    const sides: Record<string, string[]> = {
      "top-left": ["top", "left"], "top-middle": ["top"], "top-right": ["top", "right"],
      "left-middle": ["left"], "right-middle": ["right"],
      "bottom-left": ["bottom", "left"], "bottom-middle": ["bottom"], "bottom-right": ["bottom", "right"],
    };
    const oracle = (sides[entry.anchor] ?? []).includes(entry.side) && entry.path.length > 0 && equal(entry.path, entry.resolved);
    expect(oracle).toBe(entry.valid);
    expect(agentPanelPathMatchesV1(entry.side, entry.anchor, entry.path, entry.resolved ?? undefined)).toBe(oracle);
  });
});
