/** 🏐️ Checks the attack support assignments against independent geometric vectors.
 * @see ./🥒️.feature
 * @see ./🐍️.py */
import { describe, expect, it } from "vitest";
import { INITIAL_STATE, apply, planRally } from "../../🔨️modules/🎬️rally/🟦️.ts";
import { attackSupportSlots } from "../../🔨️modules/🎬️rally/🎭️choreograph/🟦️.ts";
import { blockSlots } from "../../🔨️modules/🎬️rally/🗺️plan/🟦️.ts";

describe("attack support", () => {
  it("keeps the setter and hitter on contact assignments and separates the indoor support", () => {
    const state = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: 1, opponentRotation: 1, serving: "us", seed: 1 }).state;
    expect(attackSupportSlots(state, "away", "S", "OH1")).toEqual({ MB1: { x: -2.4, y: 0, z: 0.5 }, OPP: { x: -3.8, y: 0, z: 3.9 }, OH2: { x: -6.5, y: 0, z: -0.8 }, L: { x: -6, y: 0, z: 0 } });
  });
  it("assigns no extra target to either beach contact player", () => {
    const state = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, opponentRotation: 1, serving: "us", seed: 1 }).state;
    expect(attackSupportSlots(state, "away", "P2", "P1", "P1")).toEqual({});
    expect(attackSupportSlots(state, "away", "P1", "P2", "P2")).toEqual({});
  });
});

describe("two-player block spacing", () => {
  it("keeps the lead contact fixed and the second blocker on the net line, including near each antenna", () => {
    for (const centre of [-4.1, 0, 4.1]) {
      const [lead, second] = blockSlots(centre, 4.5, 2);
      expect(lead).toBeCloseTo(centre - 0.28);
      expect(Math.abs(second! - lead!)).toBeCloseTo(1.05);
      expect(Math.abs(second!)).toBeLessThanOrEqual(4.5);
    }
    expect(blockSlots(2.4, 4, 1)).toEqual([2.4]);
  });
  it("keeps each blocked ball on its lead blocker's anchor across indoor rotations and attack lanes", () => {
    for (let rotation = 1; rotation <= 6; rotation++) for (const setChoice of ["outside", "quick", "opposite"] as const) {
      const state = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: rotation as 1, opponentRotation: rotation as 1, serving: "us", seed: 107 }).state;
      const { plan } = planRally(state, { attackOutcome: "blocked", winner: "us", receptionQuality: "perfect", setChoice });
      const contact = plan.steps.find((step) => step.kind === "block")!;
      expect(plan.blocks).toHaveLength(2);
      expect(plan.blocks[0]!.at).toEqual(contact.at);
      expect(Math.abs(plan.blocks[1]!.at.z - contact.at.z)).toBeCloseTo(1.05);
      expect(plan.blocks[1]!.at.x).toBe(contact.at.x);
      expect(Math.abs(plan.blocks[1]!.at.z)).toBeLessThanOrEqual(4.5);
    }
  });
});
