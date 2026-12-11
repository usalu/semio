/** 🦥️ Subject of the lazily loaded axonometric depiction: before it is loaded the synchronous `depict` and `modelScene` refuse the viewpoint with a named, bilingual error, `loadAxonometric` and the asynchronous `depictAsync` and `modelSceneAsync` load it once, and the planar viewpoints never need it. ajv is the oracle; it never loads the module.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { AssetDocument } from "../../🧬️schema/🟦️.ts";
import { AxonometricNotLoadedError, defaultDepictionOptions, depict, depictAsync, loadAxonometric, modelScene, modelSceneAsync } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

const asset = (JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as AssetDocument).asset;
const state = evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: 100 } });
const options = defaultDepictionOptions("realistic", "light-line", "en", 100, "axonometric");
const ajv = new Ajv({ strict: true });
const judge = (schema: object, value: unknown): boolean => ajv.compile(schema)(value) as boolean;
const refusal = (): { en: string; de: string } => {
  try {
    depict(state, options);
  } catch (error) {
    if (error instanceof AxonometricNotLoadedError) return error.reason;
    throw error;
  }
  throw new Error("the synchronous axonometric depiction was not refused");
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "planar-needs-nothing": {
      subject: () => {
        const elevation = depict(state, defaultDepictionOptions("realistic", "light-line", "en", 100, "elevation")).metadata.viewpoint;
        const layers = modelScene(state, { viewpoint: "plan" }).layers.length;
        assert.equal(elevation, "elevation");
        assert.ok(layers > 0);
        return { projection: { viewpoint: elevation, drawsLayers: layers > 0 } };
      },
      oracle: () => {
        const scene = depict(state, defaultDepictionOptions("realistic", "light-line", "en", 100, "elevation"));
        return { projection: { viewpoint: judge({ type: "object", properties: { viewpoint: { const: "elevation" } }, required: ["viewpoint"] }, scene.metadata) ? "elevation" : "other", drawsLayers: judge({ type: "array", minItems: 1 }, modelScene(state, { viewpoint: "plan" }).layers) } };
      },
    },
    "refused-by-name": {
      subject: () => {
        assert.throws(() => depict(state, options), AxonometricNotLoadedError);
        assert.throws(() => modelScene(state, { viewpoint: "axonometric" }), AxonometricNotLoadedError);
        const reason = refusal();
        assert.ok(reason.en.includes("loadAxonometric"));
        assert.ok(reason.de.includes("loadAxonometric"));
        assert.notEqual(reason.de, reason.en);
        return { projection: { namedEnglish: true, namedGerman: true, textsDiffer: true } };
      },
      oracle: () => {
        const reason = refusal();
        const schema = { type: "object", required: ["en", "de"], properties: { en: { type: "string", pattern: "loadAxonometric" }, de: { type: "string", pattern: "loadAxonometric", not: { const: reason.en } } } };
        const named = (language: "en" | "de") => judge({ type: "object", properties: { [language]: { type: "string", pattern: "loadAxonometric" } } }, reason);
        return { projection: { namedEnglish: named("en"), namedGerman: named("de"), textsDiffer: judge(schema, reason) } };
      },
    },
    "async-loads": {
      subject: async () => {
        const asynchronous = await depictAsync(state, options);
        assert.equal(asynchronous.metadata.viewpoint, "axonometric");
        assert.equal(writeSvg(depict(state, options)), writeSvg(asynchronous));
        return { projection: { viewpoint: asynchronous.metadata.viewpoint, sameBytes: true } };
      },
      oracle: async () => {
        const asynchronous = await depictAsync(state, options);
        return { projection: { viewpoint: judge({ type: "object", properties: { viewpoint: { const: "axonometric" } }, required: ["viewpoint"] }, asynchronous.metadata) ? "axonometric" : "other", sameBytes: judge({ const: writeSvg(depict(state, options)) }, writeSvg(asynchronous)) } };
      },
    },
    "load-once": {
      subject: async () => {
        await Promise.all([loadAxonometric(), loadAxonometric()]);
        const cad = await modelSceneAsync(state, { viewpoint: "axonometric" });
        assert.ok(cad.layers.length > 0);
        assert.equal(JSON.stringify(modelScene(state, { viewpoint: "axonometric" })), JSON.stringify(cad));
        return { projection: { drawsLayers: true, sameScene: true } };
      },
      oracle: async () => {
        await Promise.all([loadAxonometric(), loadAxonometric()]);
        const cad = await modelSceneAsync(state, { viewpoint: "axonometric" });
        return { projection: { drawsLayers: judge({ type: "array", minItems: 1 }, cad.layers), sameScene: judge({ const: JSON.parse(JSON.stringify(modelScene(state, { viewpoint: "axonometric" }))) }, JSON.parse(JSON.stringify(cad))) } };
      },
    },
  },
});
