/** 🧊️ Subject of the thermal scenario sensitivity on catalog assets: cold vs hot, rest vs walking, sun vs shade, wind vs calm, clothing, machine operation, vegetation, building element, passengers. Every claim is one physically expected direction with its minimum magnitude; pythermalcomfort and closed forms (🐍️.py) decide the same direction.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://pythermalcomfort.readthedocs.io/en/latest/reference/pythermalcomfort.html
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🫀️two-node-gagge/🔣️.json" with { type: "json" };
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Asset, Environment, ThermalRegion } from "../../🧬️schema/🟦️.ts";
import { catalogAsset, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { streamAssetsFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import type { EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";

const preset = (id: string): Environment => (environments.presets.find((p) => p.id === id)!.environment as Environment);
type Tweak = { readonly met?: number; readonly sunlit?: number; readonly operating?: Record<string, number> };
function solve(asset: Asset, pose: string, env: Environment, tweak: Tweak = {}) {
  const state = evaluate(asset, { kind: "pose", pose });
  const regions = Object.fromEntries(Object.entries(state.thermal.regions).map(([k, v]) => [k, tweak.sunlit === undefined ? v : { ...v, sunlitFraction: tweak.sunlit }]));
  const next: EvaluatedState = { ...state, thermal: { ...state.thermal, ...(tweak.met === undefined ? {} : { activityMet: tweak.met }), operating: { ...state.thermal.operating, ...tweak.operating }, regions } };
  return solveThermal(next, env);
}
const human = catalogAsset("walking-commuter");
const dog = catalogAsset("labrador-dog");
const car = catalogAsset("city-car");
const oak = catalogAsset("english-oak");
const door = catalogAsset("sliding-door");
const COLD = preset("winter-overcast");
const HOT = preset("summer-hot-sun");
const CALM = { ...COLD, windMS: 0.2 };
const WINDY = { ...COLD, windMS: 8 };
const claims = (entries: Record<string, boolean>) => ({ projection: entries });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "cold-versus-mild": {
      subject: () => {
        const cold = solve(human, "standing", COLD);
        const mild = solve(human, "standing", preset("office-neutral"));
        const hot = solve(human, "standing", HOT);
        return claims({
          coatSkinColderBy1: mild.regions["coat"]!.skinTempC! - cold.regions["coat"]!.skinTempC! > 1,
          coatSurfaceColderBy10: mild.regions["coat"]!.surfaceTempC - cold.regions["coat"]!.surfaceTempC > 10,
          coatSensibleLossAbove5: cold.regions["coat"]!.sensibleWM2 > 5,
          meanSkinColderBy1: cold.body!.meanSkinTempC < mild.body!.meanSkinTempC - 1,
          hotSkinWarmer: hot.body!.meanSkinTempC > mild.body!.meanSkinTempC,
          hotWettednessHigher: hot.body!.skinWettedness > mild.body!.skinWettedness + 0.05,
          hotBloodFlowDouble: hot.body!.skinBloodFlowLM2H > 2 * cold.body!.skinBloodFlowLM2H,
          hotLatentTriple: hot.totals.latentW > 3 * cold.totals.latentW,
        });
      },
    },
    "rest-versus-walking": {
      subject: () => {
        const mild = { ...preset("office-neutral"), airTempC: 18, meanRadiantTempC: 18 };
        const rest = solve(human, "standing", mild, { met: 1.2 });
        const walk = solve(human, "standing", mild, { met: 3 });
        return claims({
          metabolicRatioAbove2_3: walk.body!.metabolicW / rest.body!.metabolicW > 2.3,
          coreWarmer: walk.body!.coreTempC > rest.body!.coreTempC,
          skinBloodFlowHigher: walk.body!.skinBloodFlowLM2H > rest.body!.skinBloodFlowLM2H,
          coatSurfaceWarmerBy0_2: walk.regions["coat"]!.surfaceTempC - rest.regions["coat"]!.surfaceTempC > 0.2,
          totalReleaseAbove1_5: walk.totals.sensibleW + walk.totals.latentW > 1.5 * (rest.totals.sensibleW + rest.totals.latentW),
        });
      },
    },
    shivering: {
      subject: () => {
        const rest = solve(human, "standing", { ...COLD, airTempC: -10, meanRadiantTempC: -10, windMS: 4 }, { met: 1.2 });
        return claims({
          metabolicAboveActivity: rest.body!.metabolicW > 1.2 * 58.15 * human.thermal.body!.skinAreaM2 * 1.05,
          coreBelowSetPoint: rest.body!.coreTempC < human.thermal.body!.coreSetPointC,
        });
      },
    },
    "sun-versus-shade": {
      subject: () => {
        const sun = solve(human, "standing", HOT, { sunlit: 1 });
        const shade = solve(human, "standing", HOT, { sunlit: 0 });
        return claims({
          absorbedSolarAbove50: sun.regions["coat"]!.absorbedSolarWM2 > shade.regions["coat"]!.absorbedSolarWM2 + 50,
          surfaceWarmerBy2: sun.regions["coat"]!.surfaceTempC - shade.regions["coat"]!.surfaceTempC > 2,
          skinNotCooler: sun.body!.meanSkinTempC >= shade.body!.meanSkinTempC,
        });
      },
    },
    "wind-versus-calm": {
      subject: () => {
        const calm = solve(human, "standing", CALM);
        const windy = solve(human, "standing", WINDY);
        return claims({
          surfaceColderBy2: calm.regions["coat"]!.surfaceTempC - windy.regions["coat"]!.surfaceTempC > 2,
          convectionDouble: windy.regions["coat"]!.convectionCoefficientWM2K > 2 * calm.regions["coat"]!.convectionCoefficientWM2K,
          meanSkinColder: windy.body!.meanSkinTempC < calm.body!.meanSkinTempC,
          handSkinColder: windy.regions["hand-skin"]!.skinTempC! < calm.regions["hand-skin"]!.skinTempC!,
        });
      },
    },
    "clothing-insulation": {
      subject: () => {
        const thick = structuredClone(human) as { thermal: { regions: ThermalRegion[] } } & Asset;
        const coat = thick.thermal.regions.find((r) => r.id === "coat")!;
        (thick.thermal.regions as ThermalRegion[])[thick.thermal.regions.indexOf(coat)] = { ...coat, layers: coat.layers.map((l) => ({ ...l, resistanceM2KW: l.resistanceM2KW * 2 })) };
        const base = solve(human, "standing", COLD);
        const heavy = solve(thick, "standing", COLD);
        return claims({
          skinWarmer: heavy.regions["coat"]!.skinTempC! > base.regions["coat"]!.skinTempC!,
          surfaceColder: heavy.regions["coat"]!.surfaceTempC < base.regions["coat"]!.surfaceTempC,
          sensibleLower: heavy.regions["coat"]!.sensibleWM2 < base.regions["coat"]!.sensibleWM2,
          bareSkinCoolerThanCoatSkin: base.regions["hand-skin"]!.skinTempC! < base.regions["coat"]!.skinTempC!,
          surface5BelowSkin: base.regions["coat"]!.surfaceTempC < base.regions["coat"]!.skinTempC! - 5,
        });
      },
    },
    "physiological-range": {
      subject: () => {
        const f = solve(human, "standing", { ...preset("office-neutral"), airTempC: 20, meanRadiantTempC: 20 });
        return claims({
          skinAbove30: f.body!.meanSkinTempC > 30,
          skinBelow35_5: f.body!.meanSkinTempC < 35.5,
          coreAbove36_4: f.body!.coreTempC > 36.4,
          coreBelow37_3: f.body!.coreTempC < 37.3,
        });
      },
    },
    "furred-animal": {
      subject: () => {
        const cold = solve(dog, "standing-alert", COLD);
        const hot = solve(dog, "standing-alert", HOT);
        return claims({
          furGapAbove5: cold.regions["coat-trunk"]!.skinTempC! - cold.regions["coat-trunk"]!.surfaceTempC > 5,
          hotCoreWarmer: hot.body!.coreTempC > cold.body!.coreTempC,
          pantingLatentHigher: hot.body!.respiratoryLatentW > cold.body!.respiratoryLatentW,
        });
      },
    },
    "engine-off-versus-on": {
      subject: () => {
        const env = preset("spring-mild-sun");
        const off = solve(car, "parked", env, { operating: { "engine-load": 0, rolling: 0, braking: 0 } });
        const on = solve(car, "parked", env, { operating: { "engine-load": 1, rolling: 0, braking: 0 } });
        return claims({
          exhaustHotterBy80: on.regions["exhaust-system"]!.surfaceTempC - off.regions["exhaust-system"]!.surfaceTempC > 80,
          bayHotterBy15: on.regions["engine-bay"]!.surfaceTempC - off.regions["engine-bay"]!.surfaceTempC > 15,
          bonnetHotter: on.regions["bonnet"]!.surfaceTempC > off.regions["bonnet"]!.surfaceTempC,
          exhaustBelow600: on.regions["exhaust-system"]!.surfaceTempC < 600,
          exhaustEmitsDouble: on.regions["exhaust-system"]!.emittedRadiantWM2 > 2 * off.regions["exhaust-system"]!.emittedRadiantWM2,
          tyresNearAir: Math.abs(off.regions["tyres"]!.surfaceTempC - env.airTempC) < 20,
          totalSensibleHigher: on.totals.sensibleW > off.totals.sensibleW,
        });
      },
    },
    "sunlit-panels": {
      subject: () => {
        const sun = solve(car, "parked", HOT, { sunlit: 1 });
        const shade = solve(car, "parked", HOT, { sunlit: 0 });
        return claims({
          roofHotterBy5: sun.regions["roof"]!.surfaceTempC - shade.regions["roof"]!.surfaceTempC > 5,
          roofAboveAir: sun.regions["roof"]!.surfaceTempC > HOT.airTempC,
        });
      },
    },
    vegetation: {
      subject: () => {
        const day = solve(oak, "calm", HOT);
        const night = solve(oak, "calm", preset("summer-night"), { sunlit: 0 });
        return claims({
          sunLeafTranspiresMore: day.regions["leaf-sun"]!.latentWM2 > day.regions["leaf-shade"]!.latentWM2,
          sunLeafMoisturePositive: day.regions["leaf-sun"]!.moistureGM2H > 0,
          barkLatentZero: day.regions["trunk-bark"]!.latentWM2 === 0,
          nightLeafBelowAir: night.regions["leaf-sun"]!.surfaceTempC < preset("summer-night").airTempC,
          nightLeafNetRadiationAbove20: night.regions["leaf-sun"]!.netRadiativeWM2 > 20,
        });
      },
    },
    "conditioned-element": {
      subject: () => {
        const f = solve(door, "closed", { ...preset("winter-overcast"), airTempC: 0, meanRadiantTempC: 0, skyTempC: -4, groundTempC: 0 });
        const t = f.regions["leaf-glass"]!.surfaceTempC;
        return claims({ glassAboveExterior: t > 0, glassBelowInterior: t < 20, glassConductsAbove20: f.regions["leaf-glass"]!.conductedWM2 > 20 });
      },
    },
    passengers: {
      subject: () => {
        const c = (fixture as unknown as { cases: { id: string; asset: Record<string, any>; state: any }[] }).cases.find((x) => x.id === "neutral")!;
        const twin = structuredClone(c.asset);
        twin.thermal.passengers = [{ id: "toddler", title: { en: "Toddler", de: "Kleinkind" }, physiology: { ...twin.thermal.body, massKg: 12, skinAreaM2: 0.55, basalMetabolismW: 0, coreSetPointC: 37.0 } }];
        twin.thermal.regions.push({ ...twin.thermal.regions[0], id: "toddler-body", areaM2: 0.6, body: { segment: "trunk", metabolicShare: 1, skinFraction: 1, subject: "toddler" } });
        const inputs = { ...c.state.thermal, regions: { ...c.state.thermal.regions, "toddler-body": { exposedFraction: 1, sunlitFraction: 0 } }, passengers: { toddler: { activityMet: 1.2, breathing: null } } };
        const state = thermalState({ asset: twin as never, state: { ...c.state, thermal: inputs } });
        const alone = solveThermal(thermalState(c as never));
        const both = solveThermal(state);
        return claims({
          toddlerSolved: both.passengers["toddler"] !== undefined,
          toddlerCoreAbove36_5: both.passengers["toddler"]!.coreTempC > 36.5,
          toddlerCoreBelow38: both.passengers["toddler"]!.coreTempC < 38,
          adultCoreUnchanged: Math.abs(both.body!.coreTempC - alone.body!.coreTempC) < 0.5e-9,
          toddlerSkinPresent: both.regions["toddler-body"]!.skinTempC !== null,
          latentGrows: both.totals.latentW > alone.totals.latentW,
        });
      },
    },
    "water-bearing-surfaces": {
      subject: async () => {
        let bearing = 0;
        let finite = true;
        for await (const { asset } of streamAssetsFromFiles()) {
          if (!asset.thermal.regions.some((r) => r.model === "hydronic" || r.model === "coupled")) continue;
          bearing += 1;
          for (const pose of asset.poses)
            for (const level of [0, 0.25, 0.5, 1]) {
              const operating = Object.fromEntries(asset.thermal.operating.map((key) => [key.id, level]));
              const field = solve(asset, pose.id, preset("office-neutral"), { operating });
              for (const f of Object.values(field.regions)) if (!Number.isFinite(f.surfaceTempC)) finite = false;
            }
        }
        return claims({ bearingAssets: bearing > 0, allSurfaceTempsFinite: finite });
      },
    },
  },
});
