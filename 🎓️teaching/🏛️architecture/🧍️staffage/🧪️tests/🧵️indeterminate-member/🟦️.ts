/** 🧵️ Statically indeterminate members (a propped cantilever as root bone and as bone fixed to its parent, a two-span beam) against the anastruct finite-element solver and the closed forms (3wL/8, wL²/8, wL⁴/185EI-type, three-moment equation).
 *
 * @see ./🐍️.py — the anastruct oracle that writes `🧫️fixtures/🧵️indeterminate-member/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🧵️indeterminate-member/🔣️.json" with { type: "json" };
import { type StructureCase, buildState } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

type Expected = { propN?: number; wallN?: number; wallMomentNm?: number; closedMaxDeflectionM?: number; leftN?: number; middleN?: number; rightN?: number; reactionFyN: Record<string, number>; reactionMomentNm: Record<string, number>; deflectionM: Record<string, number>; maxDeflectionM: number };
type Case = { id: string; model: Omit<StructureCase, "oracle">; expected: Expected };
const cases = fixture.cases as unknown as Case[];
const byId = (id: string): Case => cases.find((c) => c.id === id)!;
const solve = (c: Case) => solveStructure(buildState({ ...c.model, oracle: { tool: "anastruct", version: fixture.oracle.version, values: {} } } as StructureCase));
const check = (condition: boolean, message: string): void => {
  if (!condition) throw new Error(message);
};
const close = (a: number, b: number, rel: number, abs = 1e-9): boolean => Math.abs(a - b) <= Math.max(abs, rel * Math.max(Math.abs(a), Math.abs(b)));
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;
const reaction = (c: Case, anchor: string) => solve(c).reactions.find((r) => r.anchor === anchor)!;
const residual = (c: Case): boolean => {
  const { residual: r } = solve(c);
  return Math.hypot(r.fxN, r.fyN) < 1e-9 * 20000 && Math.abs(r.mzNm) < 1e-9 * 20000;
};
const deflectionAt = (c: Case, bone: string, x: number): number => {
  const line = solve(c).members[bone]!.deflection!;
  const i = Math.min(Math.max(line.findIndex((p) => p.x >= x - 1e-12), 1), line.length - 1);
  const [a, b] = [line[i - 1]!, line[i]!];
  return a.y + ((b.y - a.y) * (x - a.x)) / (b.x - a.x);
};
const PROPPED = ["propped-root", "propped-child"];
const L = 4;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "propped-reactions": {
      subject: () => ({
        projection: PROPPED.map((id) => {
          const c = byId(id);
          const [prop, wall] = [reaction(c, "prop"), reaction(c, "wall")];
          const e = c.expected;
          const equalsClosedForm = close(prop.fyN, e.propN!, 1e-6) && close(wall.fyN, e.wallN!, 1e-6) && close(wall.mzNm, e.wallMomentNm!, 1e-6);
          check(equalsClosedForm, `closed form of ${id}`);
          check(close(prop.fyN, e.reactionFyN["4.0"]!, 1e-6) && close(wall.fyN, e.reactionFyN["0.0"]!, 1e-6) && close(wall.mzNm, e.reactionMomentNm["0.0"]!, 1e-6), `anastruct of ${id}`);
          check(residual(c), `residual of ${id}`);
          return { id, propN: round(prop.fyN, 1), wallN: round(wall.fyN, 1), wallMomentNm: round(wall.mzNm, 1), equalsClosedForm };
        }),
      }),
    },
    "propped-deflection": {
      subject: () => ({
        projection: PROPPED.map((id) => {
          const c = byId(id);
          const line = solve(c).members["beam"]!.deflection;
          check(line !== null, `${id} has a deflection line`);
          const max = Math.min(...line!.map((p) => p.y));
          const closed = c.expected.closedMaxDeflectionM!;
          const closedFormWithinHalfPercent = Math.abs(max / closed - 1) < 5e-3;
          check(closedFormWithinHalfPercent && Math.abs(max / c.expected.maxDeflectionM - 1) < 5e-3, `maximum of ${id}: ${max} vs ${closed}`);
          const propDoesNotDeflect = Math.abs(deflectionAt(c, "beam", L)) < 1e-9;
          const wallDoesNotDeflect = Math.abs(line![0]!.y) < 1e-12;
          check(propDoesNotDeflect && wallDoesNotDeflect, `supports of ${id}`);
          return { id, maxDeflectionMm: round(-max * 1000, 2), closedFormWithinHalfPercent, propDoesNotDeflect, wallDoesNotDeflect };
        }),
      }),
    },
    "unsupported-parent": {
      subject: () => {
        const c = byId("unsupported-parent");
        const [prop, wall] = [reaction(c, "prop"), reaction(c, "wall")];
        const e = c.expected;
        const equalsClosedForm = close(prop.fyN, e.propN!, 1e-6) && close(wall.fyN, e.wallN!, 1e-6) && close(wall.mzNm, e.wallMomentNm!, 1e-6);
        check(equalsClosedForm, "closed form");
        check(close(prop.fyN, e.reactionFyN["4.0"]!, 1e-6) && close(wall.fyN, e.reactionFyN["0.0"]!, 1e-6) && close(wall.mzNm, e.reactionMomentNm["0.0"]!, 1e-6), "anastruct");
        const carriesTheWholeLoad = close(prop.fyN + wall.fyN, c.expected.propN! + c.expected.wallN!, 1e-9);
        check(carriesTheWholeLoad && residual(c), "equilibrium with an unsupported parent");
        return { projection: { propN: round(prop.fyN, 1), wallN: round(wall.fyN, 1), wallMomentNm: round(wall.mzNm, 1), carriesTheWholeLoad, equalsClosedForm } };
      },
    },
    "two-span-reactions": {
      subject: () => {
        const c = byId("two-span");
        const e = c.expected;
        const [left, middle, right] = ["left", "middle", "right"].map((anchor) => reaction(c, anchor).fyN) as [number, number, number];
        const equalsThreeMoment = close(left, e.leftN!, 1e-6) && close(middle, e.middleN!, 1e-6) && close(right, e.rightN!, 1e-6);
        check(equalsThreeMoment, "three-moment equation");
        check(close(left, e.reactionFyN["0.0"]!, 1e-6) && close(middle, e.reactionFyN["3.0"]!, 1e-6) && close(right, e.reactionFyN["7.0"]!, 1e-6), "anastruct");
        check(residual(c), "residual");
        return { projection: { leftN: round(left, 1), middleN: round(middle, 1), rightN: round(right, 1), equalsThreeMoment } };
      },
    },
    "two-span-deflection": {
      subject: () => {
        const c = byId("two-span");
        const largest = Math.abs(c.expected.maxDeflectionM);
        const mm: Record<string, number> = {};
        for (const [key, value] of Object.entries(c.expected.deflectionM)) {
          const got = deflectionAt(c, "beam", Number(key));
          check(Math.abs(got - value) < 5e-3 * largest, `deflection at ${key}: ${got} vs ${value}`);
          if (key !== "1.0") mm[key] = round(-got * 1000, 2);
        }
        const supportsDoNotDeflect = ["0.0", "3.0", "7.0"].every((key) => Math.abs(deflectionAt(c, "beam", Number(key))) < 1e-3 * largest);
        check(supportsDoNotDeflect, "supports");
        return { projection: { mm: Object.fromEntries(Object.entries(mm).sort((a, b) => Number(a[0]) - Number(b[0]))), supportsDoNotDeflect } };
      },
    },
    "frame-with-slings": {
      subject: () => {
        const c = byId("frame-with-slings");
        const e = c.expected as Expected & { sling1N: number; sling2N: number; sling1AlongNormal: boolean };
        const result = solve(c);
        const [left, right] = ["left", "right"].map((anchor) => result.reactions.find((r) => r.anchor === anchor)!.fyN) as [number, number];
        const [sling1, sling2] = [60, 120].map((degrees, i) => {
          const r = result.reactions.find((x) => x.anchor === `sling-${i + 1}`)!;
          return r.fxN * Math.cos((degrees * Math.PI) / 180) + r.fyN * Math.sin((degrees * Math.PI) / 180);
        }) as [number, number];
        const equalsAnastruct = close(left, e.leftN!, 1e-6) && close(right, e.rightN!, 1e-6) && close(sling1, e.sling1N, 1e-6) && close(sling2, e.sling2N, 1e-6);
        check(equalsAnastruct, `anastruct: ${left} ${right} ${sling1} ${sling2}`);
        const slingsAlongNormal = ["sling-1", "sling-2"].every((anchor, i) => {
          const r = result.reactions.find((x) => x.anchor === anchor)!;
          const radians = (([60, 120][i] ?? 0) * Math.PI) / 180;
          return Math.abs(-r.fxN * Math.sin(radians) + r.fyN * Math.cos(radians)) < 1e-6 * 8000;
        });
        check(slingsAlongNormal && result.notes.every((n) => !/Unbalanced/.test(n.en)) && Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-6 && Math.abs(result.residual.mzNm) < 1e-6, "equilibrium");
        check(result.notes.some((n) => /one frame/.test(n.en)), "solved as one frame");
        return { projection: { leftN: round(left, 1), rightN: round(right, 1), sling1N: round(sling1, 1), sling2N: round(sling2, 1), slingsAlongNormal } };
      },
    },
    "released-bearing": {
      subject: () => {
        const c = byId("released-bearing");
        const e = c.expected as Expected & { leftN: number; slingN: number; continuousRightN: number; handLeftN: number; handSlingN: number };
        const result = solve(c);
        const [left, right, sling] = ["bearing-l", "bearing-r", "sling"].map((anchor) => result.reactions.find((r) => r.anchor === anchor)!);
        const equalsHand = close(left!.fyN, e.handLeftN, 1e-6) && close(sling!.fyN, e.handSlingN, 1e-6);
        check(equalsHand && close(left!.fyN, e.leftN, 1e-6) && close(sling!.fyN, e.slingN, 1e-6), `hand and anastruct: ${left!.fyN} ${sling!.fyN}`);
        const bearingWouldPull = e.continuousRightN < 0;
        const releasedAtZero = Math.abs(right!.fyN) < 1e-6 && !right!.active;
        check(bearingWouldPull && releasedAtZero, `the bearing is released: ${right!.fyN} ${right!.active}`);
        check(result.reactions.every((r) => r.fyN > -1e-6) && Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-6 && Math.abs(result.residual.mzNm) < 1e-6, "no support pulls and the residual vanishes");
        return { projection: { leftN: round(left!.fyN, 1), slingN: round(sling!.fyN, 1), rightN: round(right!.fyN, 1) + 0, bearingWouldPull } };
      },
    },
  },
});
