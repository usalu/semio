/** ♾️ Invariance of the physical scenario under the representation selector and the zoom; subject: canonical JSON text, oracle: fast-deep-equal of the parsed physical parts and mathjs for the nominal height.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/👤️sample-figure/🔣️.json — the figure
 */
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { evaluate as evaluateExpression } from "mathjs";
import deepEqual from "fast-deep-equal";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { AssetDocument } from "../../🧬️schema/🟦️.ts";
import type { EvaluationQuery, RepresentationSelector } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate, rigBounds } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";
import { solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";

const asset = (JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as AssetDocument).asset;
const selectors: RepresentationSelector[] = [{ kind: "scale", scale: { denominator: 200 } }, { kind: "scale", scale: { denominator: 100 } }, { kind: "scale", scale: { denominator: 120 } }, { kind: "scale", scale: { denominator: 50 } }, { kind: "symbol", symbol: "position-dot" }];
const queries: EvaluationQuery[] = [{ kind: "pose", pose: "stand" }, { kind: "pose", pose: "carry-bag", timeS: 1.3 }, { kind: "clip", clip: "walk", timeS: 0.71 }, { kind: "clip", clip: "idle-breathing", timeS: 2.2 }];
const physical = (state: ReturnType<typeof evaluate>) => JSON.parse(JSON.stringify({ timeS: state.timeS, frame: state.frame, phase: state.phase, bones: state.bones, anchors: state.anchors, contacts: state.contacts, loads: state.loads, thermal: state.thermal, respiration: state.respiration, cycle: state.cycle, kinematics: state.kinematics, rig: rigBounds(state) }));
const geometry = (state: ReturnType<typeof evaluate>) => JSON.stringify(state.shapes.elevation.map((e) => [e.shape.id, e.rings]));

const pairs = (): [EvaluationQuery, RepresentationSelector][] => queries.flatMap((query) => selectors.map((selector): [EvaluationQuery, RepresentationSelector] => [query, selector]));
const standQuery: EvaluationQuery = { kind: "pose", pose: "stand" };
const drawnAt = (denominator: number) => geometry(evaluate(asset, standQuery, { kind: "scale", scale: { denominator } }));
const carry: EvaluationQuery = { kind: "pose", pose: "carry-bag" };
const transportQuery: EvaluationQuery = { kind: "pose", pose: "stand", timeS: 3 };
const heightAt = (denominator: number): number => {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
  return state.bounds.maxY - state.bounds.minY;
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "selector-invariance": {
      subject: () => {
        for (const query of queries) {
          const reference = JSON.stringify(physical(evaluate(asset, query)));
          for (const selector of selectors) assert.equal(JSON.stringify(physical(evaluate(asset, query, selector))), reference);
        }
        return { projection: { identicalForEverySelector: true, comparisons: pairs().length } };
      },
      oracle: () => ({ projection: { identicalForEverySelector: pairs().every(([query, selector]) => deepEqual(physical(evaluate(asset, query)), physical(evaluate(asset, query, selector)))), comparisons: pairs().length } }),
    },
    "drawn-geometry-differs": {
      subject: () => {
        const drawn = [200, 100, 50].map(drawnAt);
        assert.equal(new Set(drawn).size, 3);
        assert.equal(drawnAt(120), drawn[1]);
        return { projection: { pairwiseDifferent: true, scale120EqualsScale100: true } };
      },
      oracle: () => {
        const [a, b, c] = [200, 100, 50].map(drawnAt);
        return { projection: { pairwiseDifferent: !deepEqual(a, b) && !deepEqual(b, c) && !deepEqual(a, c), scale120EqualsScale100: deepEqual(drawnAt(120), b) } };
      },
    },
    "solutions-invariance": {
      subject: () => {
        const thermal = JSON.stringify(solveThermal(evaluate(asset, carry)));
        const structure = JSON.stringify(solveStructure(evaluate(asset, carry)));
        for (const selector of selectors) {
          const state = evaluate(asset, carry, selector);
          assert.equal(JSON.stringify(solveThermal(state)), thermal);
          assert.equal(JSON.stringify(solveStructure(state)), structure);
        }
        return { projection: { thermalIdentical: true, structureIdentical: true } };
      },
      oracle: () => {
        const thermal = solveThermal(evaluate(asset, carry));
        const structure = solveStructure(evaluate(asset, carry));
        const states = selectors.map((selector) => evaluate(asset, carry, selector));
        return { projection: { thermalIdentical: states.every((state) => deepEqual(JSON.parse(JSON.stringify(solveThermal(state))), JSON.parse(JSON.stringify(thermal)))), structureIdentical: states.every((state) => deepEqual(JSON.parse(JSON.stringify(solveStructure(state))), JSON.parse(JSON.stringify(structure)))) } };
      },
    },
    "transport-purity": {
      subject: () => {
        const field = JSON.stringify(solveTransport(asset, transportQuery, asset.thermal.environment));
        assert.equal(JSON.stringify(solveTransport(asset, transportQuery, asset.thermal.environment)), field);
        assert.ok(JSON.parse(field).emitters.length > 0);
        return { projection: { identical: true, hasEmitters: true } };
      },
      oracle: () => {
        const first = JSON.parse(JSON.stringify(solveTransport(asset, transportQuery, asset.thermal.environment)));
        const second = JSON.parse(JSON.stringify(solveTransport(asset, transportQuery, asset.thermal.environment)));
        return { projection: { identical: deepEqual(first, second), hasEmitters: first.emitters.length > 0 } };
      },
    },
    "nominal-dimensions": {
      subject: () => {
        for (const denominator of [200, 100, 50]) assert.ok(Math.abs(heightAt(denominator) - asset.dimensions.heightM) < 0.05);
        return { projection: { heightWithin0p05m: [200, 100, 50] } };
      },
      oracle: () => ({ projection: { heightWithin0p05m: [200, 100, 50].filter((denominator) => evaluateExpression("abs(measured - nominal) < 0.05", { measured: heightAt(denominator), nominal: asset.dimensions.heightM }) === true) } }),
    },
  },
});
