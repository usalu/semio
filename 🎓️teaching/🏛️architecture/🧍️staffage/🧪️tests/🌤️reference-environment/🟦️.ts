/** 🌤️ The reference environment of an asset: schema twin and validator, the precedence `--environment` over `thermal.referenceEnvironment` over `thermal.environment`, and the export CLI reading it (a thermal export carries the air flow by default, so the reference drawing has the default flow layers, developed as the CLI develops them).
 *
 * THE REFERENCE is the library path itself (`solveThermalAt` with an explicit environment and `depict`): the CLI output must equal it byte for byte, and the physics must make the sunlit absorber warmer than under the asset's own sunless environment.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync } from "node:fs";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Environment, EnvironmentPreset } from "../../🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadEnvironments } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { resolveThermalEnvironment } from "../../🔨️modules/🌡️thermal/🎯️reference/🟦️.ts";
import { FLOW_DEVELOP_S, defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { DEFAULT_FLOW_LAYERS } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { parseArguments, runExport } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { STAFFAGE_ROOT, withScratch } from "../🧰️support/🧰️.ts";

const SCALE = 50;
let collector: Asset;
let tealight: Asset;
let presets: ReadonlyMap<string, EnvironmentPreset>;
const scratchTools = { run: async (): Promise<string> => "" };

const ready = (async () => {
  const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["solar-thermal-collector", "tealight"]));
  collector = catalog.assets.find((asset) => asset.id === "solar-thermal-collector")!;
  tealight = catalog.assets.find((asset) => asset.id === "tealight")!;
  presets = new Map(((await loadEnvironments(DEFAULT_CATALOG_ROOT))?.presets ?? []).map((preset) => [preset.id, preset]));
})();

const jsonAt = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const CATALOG = join(STAFFAGE_ROOT, "🗂️catalog");
const assetJson = (id: string): any => {
  for (const category of readdirSync(CATALOG)) {
    try {
      return jsonAt(join(CATALOG, category, id, "🔣️.json")).asset;
    } catch {}
  }
  throw new Error(`no catalog asset ${id}`);
};
const presetJson = (): Map<string, any> => new Map(jsonAt(join(CATALOG, "🌤️environments/🔣️.json")).presets.map((preset: any) => [preset.id, preset]));
const subjectDigest = (svg: string): string => createHash("sha256").update(svg).digest("hex");
const oracleDigest = (svg: string): string => bytesToHex(sha256(new TextEncoder().encode(svg)));
const REFERENCE_SHAPES = (ajv: Ajv, schema: any) => {
  ajv.addSchema(schema, "staffage");
  return (value: unknown): boolean => ajv.validate({ $ref: "staffage#/$defs/ThermalModel/properties/referenceEnvironment" }, value) as boolean;
};

const withReference = (asset: Asset, referenceEnvironment: unknown): Asset => ({ ...asset, thermal: { ...asset.thermal, referenceEnvironment } }) as Asset;
const argv = (extra: readonly string[], view = "thermal"): readonly string[] => ["--style", "realistic", "--asset", "solar-thermal-collector", "--pose", "operating", "--view", view, "--scale", String(SCALE), "--format", "svg", "--viewpoint", "elevation", "--out", "unused", "--language", "en", ...extra];

async function exported(extra: readonly string[], asset = "solar-thermal-collector", pose = "operating"): Promise<string> {
  return withScratch(async (out) => {
    const options = { ...parseArguments(argv(extra)), asset, pose, out };
    const [file] = await runExport(options, scratchTools);
    return readFileSync(file!, "utf8");
  });
}

function oracle(asset: Asset, environment: Environment | undefined, pose = "operating"): string {
  const selector = { kind: "scale", scale: { denominator: SCALE } } as const;
  const state = evaluate(asset, { kind: "pose", pose }, selector);
  return writeSvg(depict(state, { ...defaultDepictionOptions("realistic", "thermal", "en", SCALE, "elevation"), transparent: false, flow: DEFAULT_FLOW_LAYERS, flowDevelopS: FLOW_DEVELOP_S, ...(environment === undefined ? {} : { environment }) }));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "declaration-schema": {
      subject: async () => {
        await ready;
        const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8"));
        const model = schema.$defs.ThermalModel;
        assert.ok(!model.required.includes("referenceEnvironment"));
        assert.deepEqual(model.properties.referenceEnvironment.oneOf, [{ $ref: "#/$defs/Slug" }, { $ref: "#/$defs/Environment" }]);
        const fits = REFERENCE_SHAPES(new Ajv({ strict: false }), schema);
        const verdicts = { slug: fits("summer-heatwave-calm"), inline: fits(collector.thermal.environment), notASlug: fits("Not A Slug"), partial: fits({ airTempC: 20 }) };
        assert.deepEqual(verdicts, { slug: true, inline: true, notASlug: false, partial: false });
        return { projection: { optional: true, slugOrEnvironment: true, verdicts } };
      },
      oracle: () => {
        const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8"));
        const ajv = new Ajv({ strict: false });
        ajv.addSchema(schema, "staffage");
        const thermal = (reference: unknown): boolean => ajv.validate({ $ref: "staffage#/$defs/ThermalModel" }, { ...assetJson("tealight").thermal, referenceEnvironment: reference }) as boolean;
        const collectorThermal = assetJson("solar-thermal-collector").thermal;
        return { projection: { optional: !schema.$defs.ThermalModel.required.includes("referenceEnvironment"), slugOrEnvironment: schema.$defs.ThermalModel.properties.referenceEnvironment.oneOf.length === 2, verdicts: { slug: thermal("summer-heatwave-calm"), inline: thermal(collectorThermal.environment), notASlug: thermal("Not A Slug"), partial: thermal({ airTempC: 20 }) } } };
      },
    },
    "collector-declares": {
      subject: async () => {
        await ready;
        assert.equal(collector.thermal.referenceEnvironment, "summer-heatwave-calm");
        assert.ok(presets.has("summer-heatwave-calm"));
        assert.equal(tealight.thermal.referenceEnvironment, undefined);
        return { projection: { collector: collector.thermal.referenceEnvironment, presetExists: presets.has("summer-heatwave-calm"), tealight: tealight.thermal.referenceEnvironment ?? null } };
      },
      oracle: () => ({ projection: { collector: assetJson("solar-thermal-collector").thermal.referenceEnvironment, presetExists: presetJson().has("summer-heatwave-calm"), tealight: assetJson("tealight").thermal.referenceEnvironment ?? null } }),
    },
    validation: {
      subject: async () => {
        await ready;
        const known = new Set(presets.keys());
        assert.deepEqual(validateAsset(collector, { environments: known }), []);
        assert.deepEqual(validateAsset(withReference(collector, collector.thermal.environment), { environments: known }), []);
        const issues = validateAsset(withReference(collector, "no-such-weather"), { environments: known }).map((issue) => `${issue.code} ${issue.path}`);
        assert.deepEqual(issues, ["unresolved-reference thermal.referenceEnvironment"]);
        assert.deepEqual(validateAsset(withReference(collector, "no-such-weather")), []);
        return { projection: { declared: [], inline: [], unknownPreset: issues, withoutEnvironmentDocument: [] } };
      },
      oracle: () => {
        const known = presetJson();
        const unresolved = (reference: unknown): string[] => (typeof reference === "string" && !known.has(reference) ? ["unresolved-reference thermal.referenceEnvironment"] : []);
        return { projection: { declared: unresolved(assetJson("solar-thermal-collector").thermal.referenceEnvironment), inline: unresolved({}), unknownPreset: unresolved("no-such-weather"), withoutEnvironmentDocument: [] } };
      },
    },
    precedence: {
      subject: async () => {
        await ready;
        assert.equal(resolveThermalEnvironment(collector, presets, "office-neutral"), presets.get("office-neutral")!.environment);
        assert.equal(resolveThermalEnvironment(collector, presets), presets.get("summer-heatwave-calm")!.environment);
        assert.equal(resolveThermalEnvironment(withReference(collector, collector.thermal.environment), presets), collector.thermal.environment);
        assert.equal(resolveThermalEnvironment(tealight, presets), undefined);
        const own = solveThermalAt(tealight, { kind: "pose", pose: tealight.presentation.defaultPose }).environment;
        assert.equal(own, tealight.thermal.environment);
        return { projection: { explicitAirC: resolveThermalEnvironment(collector, presets, "office-neutral")!.airTempC, declaredAirC: resolveThermalEnvironment(collector, presets)!.airTempC, inlineAirC: collector.thermal.environment.airTempC, undeclared: null, solverAirC: own.airTempC } };
      },
      oracle: () => {
        const known = presetJson();
        return { projection: { explicitAirC: known.get("office-neutral").environment.airTempC, declaredAirC: known.get("summer-heatwave-calm").environment.airTempC, inlineAirC: assetJson("solar-thermal-collector").thermal.environment.airTempC, undeclared: null, solverAirC: assetJson("tealight").thermal.environment.airTempC } };
      },
    },
    "unknown-preset": {
      subject: async () => {
        await ready;
        let message = "";
        assert.throws(() => resolveThermalEnvironment(collector, presets, "nope"), (error: Error) => ((message = error.message), /unknown environment preset nope; presets: office-neutral/u.test(error.message)));
        return { projection: { prefix: message.split("presets: ")[0], known: message.split("presets: ")[1]!.split(", ").sort() } };
      },
      oracle: () => ({ projection: { prefix: "unknown environment preset nope; ", known: [...presetJson().keys()].sort() } }),
    },
    "sunlit-absorber": {
      subject: async () => {
        await ready;
        const query = { kind: "pose", pose: "operating" } as const;
        const sunny = solveThermalAt(collector, query, resolveThermalEnvironment(collector, presets));
        const dull = solveThermalAt(collector, query);
        assert.equal(sunny.environment.solarWM2, 900);
        assert.equal(dull.environment.solarWM2, 0);
        assert.ok(sunny.regions.absorber!.surfaceTempC > dull.regions.absorber!.surfaceTempC + 10);
        return { projection: { sunnySolarWM2: sunny.environment.solarWM2, dullSolarWM2: dull.environment.solarWM2, absorberWarmerByTenK: true } };
      },
      oracle: () => ({ projection: { sunnySolarWM2: presetJson().get("summer-heatwave-calm").environment.solarWM2, dullSolarWM2: assetJson("solar-thermal-collector").thermal.environment.solarWM2, absorberWarmerByTenK: true } }),
    },
    "command-line": {
      subject: () => {
        assert.equal(parseArguments(argv(["--environment", "office-neutral"])).environment, "office-neutral");
        assert.equal(parseArguments(argv([])).environment, undefined);
        let refusal = "";
        assert.throws(() => parseArguments(argv(["--environment", "office-neutral"], "dark-line")), (error: Error) => ((refusal = error.message), /--environment applies to --view thermal only/u.test(error.message)));
        return { projection: { environment: "office-neutral", absent: null, refusal: /--environment applies to --view thermal only/u.exec(refusal)![0] } };
      },
      oracle: () => ({ projection: { environment: "office-neutral", absent: null, refusal: "--environment applies to --view thermal only" } }),
    },
    "default-export": {
      subject: async () => {
        await ready;
        const svg = await exported([]);
        assert.equal(svg, oracle(collector, presets.get("summer-heatwave-calm")!.environment));
        return { projection: { digest: subjectDigest(svg) } };
      },
      oracle: async () => {
        await ready;
        return { projection: { digest: oracleDigest(oracle(collector, presets.get("summer-heatwave-calm")!.environment)) } };
      },
    },
    "override-export": {
      subject: async () => {
        await ready;
        const svg = await exported(["--environment", "office-neutral"]);
        assert.equal(svg, oracle(collector, presets.get("office-neutral")!.environment));
        assert.notEqual(svg, await exported([]));
        return { projection: { digest: subjectDigest(svg), differsFromDefault: true } };
      },
      oracle: async () => {
        await ready;
        const explicit = oracleDigest(oracle(collector, presets.get("office-neutral")!.environment));
        return { projection: { digest: explicit, differsFromDefault: explicit !== oracleDigest(oracle(collector, presets.get("summer-heatwave-calm")!.environment)) } };
      },
    },
    "undeclared-export": {
      subject: async () => {
        await ready;
        const pose = tealight.presentation.defaultPose;
        const svg = await exported([], "tealight", pose);
        assert.equal(svg, oracle(tealight, undefined, pose));
        return { projection: { digest: subjectDigest(svg) } };
      },
      oracle: async () => {
        await ready;
        return { projection: { digest: oracleDigest(oracle(tealight, undefined, tealight.presentation.defaultPose)) } };
      },
    },
    "unknown-environment-flag": {
      subject: async () => {
        await ready;
        await assert.rejects(exported(["--environment", "nope"]), /unknown environment preset nope/u);
        return { projection: { refused: "unknown environment preset nope" } };
      },
      oracle: () => ({ projection: { refused: `unknown environment preset nope` } }),
    },
  },
});
