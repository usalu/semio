/** 🧍️ Two-foot stance of a person-like rig: the feet share the load by the lever rule, a hand load flips which foot carries more, and the shoulder moment is load × perpendicular lever arm. The subject solves the structure with the owned solver; anastruct (`🐍️.py`) is the oracle.
 *
 * @see ./🐍️.py — the anastruct oracle
 * @see ./🥒️.feature — the scenarios
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("🧍️two-foot-stance");
const solved = Object.fromEntries(doc.scenarios.map((sc) => [sc.id, solveStructure(buildState(doc, sc))]));
const foot = (id: string, side: string) => solved[id]!.reactions.find((r) => r.anchor === `foot-${side}`)!;
const LOADED = ["unloaded", "reach-right", "reach-left"] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "lever-rule": {
      subject: () => ({
        projection: Object.fromEntries(
          LOADED.map((id) => {
            const result = solved[id]!;
            assert.ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 1000);
            assert.ok(Math.abs(result.residual.mzNm) < 1e-9 * 1000);
            return [id, { reactionLeftN: foot(id, "left").fyN, reactionRightN: foot(id, "right").fyN, pressureLeftKPa: foot(id, "left").pressurePa! / 1000, pressureRightKPa: foot(id, "right").pressurePa! / 1000 }];
          }),
        ),
      }),
    },
    "shoulder-load": {
      subject: () => ({
        projection: Object.fromEntries(
          LOADED.map((id) => {
            const joint = solved[id]!.joints["arm"]!;
            return [id, { shoulderMomentNm: joint.momentNm, shoulderAxialN: joint.axialN, shoulderShearN: joint.shearN, shoulderFxN: joint.fxN, shoulderFyN: joint.fyN }];
          }),
        ),
      }),
    },
    "heavier-foot": {
      subject: () => {
        assert.ok(foot("unloaded", "right").fyN > foot("unloaded", "left").fyN);
        assert.ok(foot("reach-right", "right").fyN > foot("reach-right", "left").fyN);
        assert.ok(foot("reach-left", "left").fyN > foot("reach-left", "right").fyN);
        return { projection: Object.fromEntries(LOADED.map((id) => [id, foot(id, "left").fyN > foot(id, "right").fyN ? "left" : "right"])) };
      },
    },
    "lift-off": {
      subject: () => {
        const result = solved["reach-far-right"]!;
        assert.equal(foot("reach-far-right", "left").active, false);
        assert.equal(foot("reach-far-right", "left").fyN, 0);
        assert.equal(foot("reach-far-right", "right").active, true);
        assert.ok(result.notes.some((n) => n.en.includes("lifted off")));
        assert.ok(foot("reach-far-right", "right").cop!.x < 0.15 + 0.125);
        assert.ok(Math.abs(result.residual.mzNm) < 1e-9 * 1000);
        return { projection: Object.fromEntries(doc.scenarios.map((sc) => [sc.id, solved[sc.id]!.reactions.some((r) => r.anchor.startsWith("foot-") && r.active === false)])) };
      },
    },
    "shoulder-moment": {
      subject: () => {
        const sc = doc.scenarios.find((s) => s.id === "reach-left")!;
        const hand = sc.loads![0]!;
        const shoulder = solved["reach-left"]!.joints["arm"]!.at;
        const arm = doc.bones.find((b) => b.id === "arm")!.mass!.kg;
        const handArm = hand.at.x - shoulder.x;
        const armCom = solved["reach-left"]!.segmentWeights.filter((f) => f.bone === "arm").reduce((a, f) => a + f.fyN * (f.at.x - shoulder.x), 0);
        const moment = solved["reach-left"]!.joints["arm"]!.momentNm;
        assert.ok(near(moment, hand.fyN * handArm + armCom, 1e-9));
        assert.ok(moment > 0);
        assert.ok(solved["reach-right"]!.joints["arm"]!.momentNm < 0);
        assert.ok(Math.abs(solved["unloaded"]!.joints["arm"]!.momentNm) < 1e-9);
        assert.equal(arm, 4);
        return { projection: { reachLeftNm: moment, reachLeftPositive: moment > 0, reachRightNegative: solved["reach-right"]!.joints["arm"]!.momentNm < 0, unloadedNm: Math.round(solved["unloaded"]!.joints["arm"]!.momentNm * 1e9) / 1e9, armKg: arm } };
      },
    },
    "joint-consistency": {
      subject: () => {
        const result = solved["reach-left"]!;
        const trunk = result.joints["trunk"]!;
        const kids = ["head", "arm"].map((id) => result.joints[id]!);
        const own = result.segmentWeights.filter((f) => f.bone === "trunk");
        assert.ok(near(trunk.fyN, kids.reduce((a, j) => a + j.fyN, 0) - own.reduce((a, f) => a + f.fyN, 0), 1e-9));
        return { projection: { trunkFyN: trunk.fyN } };
      },
    },
    "clinical-notes": {
      subject: () => {
        const notes = solved["unloaded"]!.notes;
        const english = notes.some((n) => n.en.includes("not clinically validated"));
        const german = notes.some((n) => n.de.includes("nicht klinisch validierte") || n.de.includes("keine klinisch validierten"));
        assert.ok(english && german);
        return { projection: { anatomical: doc.kind === "anatomical", notEnglish: english, notGerman: german } };
      },
    },
  },
});
