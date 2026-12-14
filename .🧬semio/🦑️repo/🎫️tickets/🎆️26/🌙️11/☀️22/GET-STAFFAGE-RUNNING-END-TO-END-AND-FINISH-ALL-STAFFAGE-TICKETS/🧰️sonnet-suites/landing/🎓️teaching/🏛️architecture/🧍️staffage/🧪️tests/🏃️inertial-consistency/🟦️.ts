/** 🏃️ Inertial consistency: for a moving body the reactions sum to Σ m (g + a) (d'Alembert), friction is capped at μ·N, flight carries no reaction and the quasi-static twin ignores the accelerations.
 *
 * The subject answers with the owned solver and the stored oracle values; `🐍️.py` answers the same statements with numpy. The last scenario checks where the catalog check looks: a clip of the sample figure whose arm velocity steps at two keys passes at 9 and 17 evenly spaced times and fails at 33 and at the balance instants.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the numpy oracle that writes `🧫️fixtures/🏃️inertial-consistency/🔣️.json`
 * @see ../../🔨️modules/🗂️catalog/🩺️check/🟦️.ts — the balance instants of the catalog check
 * @see https://numpy.org/doc/stable/reference/generated/numpy.linalg.solve.html
 */
import { deepStrictEqual, ok, strictEqual } from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";
import { balanceInstants, balanceProblems, checkAsset } from "../../🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { UNCHECKED_PROFILE } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import type { Asset, Clip } from "../../🧬️schema/🟦️.ts";

const doc = loadCase("🏃️inertial-consistency");
const values = doc.oracle.values as Record<string, Record<string, number>>;
const scenario = (id: string) => doc.scenarios.find((s) => s.id === id)!;
const solve = (id: string) => solveStructure(buildState(doc, scenario(id)));
const reaction = (id: string, side: string) => solve(id).reactions.find((r) => r.anchor === `foot-${side}`)!;

function required(id: string): { x: number; y: number } {
  const sc = scenario(id);
  const dynamic = (sc.dynamics ?? doc.dynamics) === "inertial";
  return doc.bones.reduce((acc, b) => {
    const a = dynamic ? (sc.accelerations?.[b.id] ?? { x: 0, y: 0 }) : { x: 0, y: 0 };
    return { x: acc.x + (b.mass?.kg ?? 0) * a.x, y: acc.y + (b.mass?.kg ?? 0) * (doc.gravityMS2 + a.y) };
  }, { x: 0, y: 0 });
}

type Sampling = { readonly figure: string; readonly samples: number; readonly clip: Clip };
const sampling = (doc as unknown as { readonly sampling: Sampling }).sampling;
const figure = (JSON.parse(readFileSync(new URL(`../../🧫️fixtures/${sampling.figure}/🔣️.json`, import.meta.url), "utf8")) as { readonly asset: Asset }).asset;
const kinked: Asset = { ...figure, clips: [...figure.clips, sampling.clip] };
const even = (count: number): number[] => Array.from({ length: count }, (_, i) => (sampling.clip.durationS * i) / (count - 1));
const timesOf = (problems: readonly string[]): number[] => problems.map((problem) => Number(/@([0-9.]+): force residual/.exec(problem)?.[1]));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "moving-balance": {
      subject: () => {
        const result = solve("moving");
        const need = required("moving");
        strictEqual(result.dynamics, "inertial");
        ok(near(result.reactions.reduce((a, r) => a + r.fyN, 0), need.y, 1e-9));
        ok(near(result.reactions.reduce((a, r) => a + r.fxN, 0), need.x, 1e-9));
        ok(near(need.y, values["moving"]!["expectedSumFyN"]!, 1e-9));
        ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * need.y);
        ok(Math.abs(result.residual.mzNm) < 1e-9 * need.y * 2);
        return { projection: { inertial: true, sumFy: true, sumFx: true, requiredEqualsFixture: true, forceResidualVanishes: true, momentResidualVanishes: true } };
      },
    },
    "moving-reactions": {
      subject: () => {
        const v = values["moving"]!;
        ok(near(reaction("moving", "left").fyN, v["normalLeftN"]!, 1e-9));
        ok(near(reaction("moving", "right").fyN, v["normalRightN"]!, 1e-9));
        ok(near(reaction("moving", "left").fxN, v["tangentLeftN"]!, 1e-9));
        ok(near(reaction("moving", "right").fxN, v["tangentRightN"]!, 1e-9));
        return { projection: { normalLeft: true, normalRight: true, tangentLeft: true, tangentRight: true } };
      },
    },
    "inertial-forces": {
      subject: () => {
        const result = solve("moving");
        ok(result.inertialForces.length >= 16);
        const fx = result.inertialForces.reduce((a, f) => a + f.fxN, 0);
        ok(near(fx, -required("moving").x, 1e-9));
        ok(result.notes.some((n) => n.en.includes("inertial (d'Alembert")));
        return { projection: { enoughForces: true, horizontalSumIsMinusMassTimesAcceleration: true, inertialModelStated: true } };
      },
    },
    "friction-saturation": {
      subject: () => {
        const v = values["friction-saturated"]!;
        const result = solve("friction-saturated");
        for (const side of ["left", "right"]) {
          const r = reaction("friction-saturated", side);
          ok(Math.abs(r.fxN) <= 0.2 * r.fyN * (1 + 1e-12));
          ok(near(r.fyN, v[`normal${side === "left" ? "Left" : "Right"}N`]!, 1e-9));
          ok(near(r.fxN, v[`tangent${side === "left" ? "Left" : "Right"}N`]!, 1e-9));
        }
        ok(near(result.residual.fxN, v["residualFxN"]!, 1e-9));
        ok(Math.abs(result.residual.fxN) > 1);
        ok(result.notes.some((n) => n.en.includes("slides")));
        ok(result.notes.some((n) => n.en.includes("Unbalanced")));
        return { projection: { cappedLeft: true, cappedRight: true, normalLeft: true, normalRight: true, tangentLeft: true, tangentRight: true, residualEqualsUnmetForce: true, residualIsLarge: true, slidesStated: true, unbalancedStated: true } };
      },
    },
    "flight-balance": {
      subject: () => {
        const result = solve("flight");
        strictEqual(result.reactions.length, 0);
        ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 1000);
        ok(Math.abs(result.residual.mzNm) < 1e-9 * 1000);
        return { projection: { noReaction: true, forceResidualVanishes: true, momentResidualVanishes: true } };
      },
    },
    "flight-note": {
      subject: () => {
        const notes = solve("flight").notes;
        ok(notes.some((n) => n.en.includes("Airborne (no supports)") && n.de.includes("Flugphase (keine Auflager)")));
        ok(notes.every((n) => !n.en.includes("Unbalanced") && !n.en.includes("Unsupported")));
        return { projection: { englishAndGermanNote: true } };
      },
    },
    "pulled-down": {
      subject: () => {
        const result = solve("pulled-down");
        const active = result.reactions.filter((r) => r.active);
        strictEqual(active.length, 1);
        strictEqual(active[0]!.anchor, values["pulled-down"]!["keptFoot"] as unknown as string);
        ok(result.notes.some((n) => n.en.includes("closest to the centre-of-mass projection")));
        return { projection: { oneActiveContact: true, keptFootIsNearestToCentreOfMass: true, noteStated: true } };
      },
    },
    "quasi-static-twin": {
      subject: () => {
        const result = solve("quasi-static");
        const weight = doc.bones.reduce((a, b) => a + (b.mass?.kg ?? 0), 0) * doc.gravityMS2;
        strictEqual(result.dynamics, "quasi-static");
        strictEqual(result.inertialForces.length, 0);
        ok(near(result.reactions.reduce((a, r) => a + r.fyN, 0), weight, 1e-9));
        ok(near(result.reactions.reduce((a, r) => a + r.fxN, 0), 0, 1e-9, 1e-9));
        ok(result.notes.some((n) => n.en.includes("quasi-static")));
        return { projection: { quasiStatic: true, noInertialForces: true, verticalSumIsWeight: true, horizontalSumVanishes: true, noteStated: true } };
      },
    },
    "clip-sampling": {
      subject: () => {
        const v = (doc.oracle.values as unknown as Record<string, { readonly aboveAtNine: number; readonly aboveAtSeventeen: number; readonly aboveAtThirtyThree: number; readonly instants: number; readonly aboveAtInstants: readonly number[] }>)["sampling"]!;
        const instants = balanceInstants(sampling.clip, sampling.samples);
        const found = balanceProblems(kinked, sampling.clip, instants);
        strictEqual(balanceProblems(kinked, sampling.clip, even(9)).length, v.aboveAtNine);
        strictEqual(balanceProblems(kinked, sampling.clip, even(17)).length, v.aboveAtSeventeen);
        strictEqual(balanceProblems(kinked, sampling.clip, even(33)).length, v.aboveAtThirtyThree);
        strictEqual(instants.length, v.instants);
        deepStrictEqual(timesOf(found), v.aboveAtInstants);
        deepStrictEqual(timesOf(checkAsset(kinked, sampling.samples, { profile: UNCHECKED_PROFILE }).filter((problem) => problem.startsWith(`clip ${sampling.clip.id}@`))), v.aboveAtInstants);
        return { projection: { passesAtNine: v.aboveAtNine === 0, passesAtSeventeen: v.aboveAtSeventeen === 0, failsAtThirtyThree: v.aboveAtThirtyThree === 2, instantsCounted: true, instantsFindTheKeys: true, checkReportsTheKeys: true } };
      },
    },
  },
});
