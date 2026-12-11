/** 🌐️ Subject of the thermal and transport multiview guard: every check of the former vitest file runs unchanged inside its scenario (🔬️checks/🟦️.ts); numpy (🐍️.py) is the oracle and states the wind drift both sides project.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://numpy.org/doc/stable/reference/routines.math.html
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";
import { SCENARIOS, scenario } from "../../🧫️fixtures/💨️transport/🟦️.ts";
import { runMatching } from "./🧱️vitest/🟦️.ts";
import "./🔬️checks/🟦️.ts";

const holds = (pattern: RegExp) => ({ subject: async () => ({ projection: { holds: (await runMatching(pattern)) > 0 } }) });
const grid = (value: number): number => Math.round(value * 1e3) / 1e3 + 0;

function driftSpeeds(): Record<string, number[]> {
  const tree = scenario("tree");
  return Object.fromEntries(
    [0, 30, 90, 180].map((bearingDeg) => {
      const wind: Environment = { ...SCENARIOS.assets.tree.thermal.environment, windMS: 1.5, windDirectionDeg: bearingDeg };
      const field = solveTransport(tree.asset, { kind: "pose", pose: "summer", timeS: 9 }, wind, { ...tree.options, turbulence: { intensity: 0, floorMS: 1e-6, lagrangianTimeS: 1 }, maxAgeS: 5 });
      const line = [...field.pathlines].sort((a, b) => b.points.length - a.points.length)[0]!;
      const last = line.points.length - 1;
      const span = line.ages[last]! - line.ages[0]!;
      return [String(bearingDeg), [grid((line.points[last]!.x - line.points[0]!.x) / span), grid((line.points[last]!.z - line.points[0]!.z) / span)]];
    }),
  );
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "thermal-one-value": holds(/gives every region one value, one legend and one range/u),
    "regions-not-visible": holds(/names the regions a viewpoint cannot see/u),
    "flow-same-place": holds(/projects one world flow field to the same place/u),
    "same-parcels": holds(/solves the same world parcels whichever view asks/u),
    "legends-identical": holds(/draws the legends of the flow layers identically/u),
    "no-arrow-on-axis": holds(/draws no arrow head on a stream that points at the viewer/u),
    "crosswind-drift": { subject: async () => ({ projection: { holds: (await runMatching(/drifts a parcel sideways with a wind bearing/u)) > 0, speeds: driftSpeeds() } }) },
    "moving-emitter": holds(/carries a moving emitter and its older parcels/u),
    "nozzle-fan": holds(/fans the breath of a nozzle/u),
    "scrubbing-equals-playing": holds(/is bitwise the same whether the field is played/u),
    "opposite-winds": holds(/blends opposite winds as a velocity vector/u),
    "loop-boundary": holds(/keeps the thermal history continuous across a clip loop boundary/u),
    "neutral-grey": holds(/states the clamped neutral grey/u),
    "legend-language": holds(/states in both languages what the absence of a hatch means/u),
    "merged-weights": holds(/weights merged regions by area times exposed fraction/u),
    "emitter-frame": holds(/places emitters by the 3D frame of a spread or twisted bone/u),
    "transient-bitwise": holds(/gives bit-identical temperatures cold, played in order/u),
    "transient-grid": holds(/plans the same grid and the same start for every query/u),
    "numpy-reference": holds(/agrees with numpy on the wind drift/u),
  },
});
