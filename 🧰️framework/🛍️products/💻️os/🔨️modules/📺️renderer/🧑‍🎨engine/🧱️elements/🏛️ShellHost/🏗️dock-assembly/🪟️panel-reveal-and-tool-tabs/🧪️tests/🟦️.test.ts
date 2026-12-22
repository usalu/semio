/** 🧪️ Verifies agent panel addresses against neutral cases and an independent equality oracle. */
import { describe, expect, test } from "vitest";
import equal from "fast-deep-equal";
import { agentPanelPathMatchesV1 } from "../🧭️agent-panel-path.ts";
import cases from "./🧫️agent-panel-path.json";

describe("agent panel path", () => {
  for (const entry of cases) test(JSON.stringify(entry), () => {
    const oracle = entry.requestedAnchor === entry.anchor && entry.path.length > 0 && equal(entry.path, entry.resolved);
    expect(oracle).toBe(entry.valid);
    expect(agentPanelPathMatchesV1(entry.requestedAnchor, entry.anchor, entry.path, entry.resolved ?? undefined)).toBe(oracle);
  });
});
