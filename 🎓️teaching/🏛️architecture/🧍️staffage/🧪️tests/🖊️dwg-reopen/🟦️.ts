/** 🖊️ Subject of the DWG export: the dependency-free Rust writer reached through its wasm module (built on demand by `repo ./📜️script.ts wasm`) writes the model scene and hands the file to ezdwg (🐍️.py) as raw output; the projection states what the writer promises.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the ezdwg oracle
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Text } from "../../🧬️schema/🟦️.ts";
import type { ModelScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { modelDrawing } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { catalog } from "../🧰️support/🧊️three-views/🟦️.ts";
import { writeDxf } from "../../🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { configureDwg, DWG_WASM_URL, DwgUnavailableError, dwgAvailability, writeDwg } from "../../🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { ensureDwgWasm, modelScene } from "../🧰️support/🧰️.ts";

const LINEWEIGHTS = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211];
const nearest = (value: number): number => LINEWEIGHTS.reduce((best, weight) => (Math.abs(weight - value) < Math.abs(best - value) ? weight : best));
const rounded = (value: number): number => Math.floor(value * 1e9 + 0.5) / 1e9 + 0;
type Row = { key: (string | number)[]; row: Record<string, unknown> };

const order = (left: Row, right: Row): number => {
  for (let index = 0; index < Math.min(left.key.length, right.key.length); index += 1) {
    const [a, b] = [left.key[index]!, right.key[index]!];
    if (a !== b) return a < b ? -1 : 1;
  }
  return left.key.length - right.key.length;
};

const entities = (scene: ModelScene): Record<string, unknown>[] =>
  scene.layers
    .flatMap((layer): Row[] => [
      ...layer.polylines.map((line) => ({ key: [layer.name, "LWPOLYLINE", line.closed ? 1 : 0, ...line.points.flatMap((point) => [rounded(point.x), rounded(point.y)])], row: { layer: layer.name, type: "LWPOLYLINE", closed: line.closed, points: line.points.map((point) => [rounded(point.x), rounded(point.y)]) } })),
      ...layer.texts.map((text) => ({ key: [layer.name, "TEXT", text.text, rounded(text.at.x), rounded(text.at.y), rounded(text.heightM), rounded(text.rotationDeg ?? 0)], row: { layer: layer.name, type: "TEXT", text: text.text, at: [rounded(text.at.x), rounded(text.at.y)], height: rounded(text.heightM), rotation: rounded(text.rotationDeg ?? 0) } })),
    ])
    .sort(order)
    .map((item) => item.row);

const drawing = (scene: ModelScene) => ({
  version: "AC1024",
  units: "meters",
  insunits: 6,
  layers: Object.fromEntries(scene.layers.map((layer) => [layer.name, { aci: layer.aci, lineweight: nearest(layer.lineweight) }])),
  entities: entities(scene),
  resolvedThroughLayer: true,
});

const turnedIn = (scene: ModelScene): number => scene.layers.flatMap((layer) => layer.texts).filter((text) => (text.rotationDeg ?? 0) !== 0).length;
const turnedInDxf = (dxf: string): number => {
  const lines = dxf.split(/\r?\n/u);
  let turned = 0;
  for (let at = 0; at + 1 < lines.length; at += 2) {
    if (lines[at]!.trim() !== "0" || lines[at + 1]!.trim() !== "TEXT") continue;
    let next = at + 2;
    while (next + 1 < lines.length && lines[next]!.trim() !== "0") {
      if (lines[next]!.trim() === "50" && Number(lines[next + 1]) !== 0) turned += 1;
      next += 2;
    }
  }
  return turned;
};
const turned = (): ModelScene => ({
  ...modelScene(),
  layers: [{ name: "dimensions", aci: 7, lineweight: 25, polylines: [], texts: [{ at: { x: 1.25, y: 2.5 }, heightM: 0.1, text: "2,5 m" }, { at: { x: 3.5, y: 0.75 }, heightM: 0.12, text: "9,8 m", rotationDeg: 90 }, { at: { x: -4.125, y: 6 }, heightM: 0.08, text: "3,2 m", rotationDeg: -30 }] }],
});
const house = (): ModelScene => modelDrawing(catalog(["street-court-house"])[0]!, 50, "second-floor-plan", { language: "en" });
const sheet = (): ModelScene => JSON.parse(readFileSync(new URL("../../🧫️fixtures/📑️sheet-model-scene/🔣️.json", import.meta.url), "utf8")) as ModelScene;
const loaded = (): void => configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
const signature = (bytes: Uint8Array): string => new TextDecoder().decode(bytes.subarray(0, 6));
const polylines = Array.from({ length: 2000 }, (_, index) => ({ closed: index % 2 === 0, points: Array.from({ length: 12 }, (__, step) => ({ x: index * 0.013 + step * 0.0071, y: step * step * 0.0003 - index * 0.002 })) }));
const big = (): ModelScene => ({ ...modelScene(), layers: [{ name: "BIG", aci: 3, lineweight: 25, polylines, texts: [] }] });
const empty = (): ModelScene => ({ ...modelScene(), layers: [] });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "wasm-module": {
      subject: async () => {
        assert.deepEqual(ensureDwgWasm(), DWG_WASM_URL);
        loaded();
        assert.deepEqual(await dwgAvailability(), { available: true, via: "wasm" });
        const bytes = await writeDwg(modelScene());
        configureDwg({});
        return { raw: bytes, projection: { version: "AC1024" } };
      },
    },
    "model-scene": {
      subject: async () => {
        loaded();
        const bytes = await writeDwg(modelScene());
        assert.equal(signature(bytes), "AC1024");
        configureDwg({});
        return { raw: bytes, projection: drawing(modelScene()) };
      },
    },
    "turned-texts": {
      subject: async () => {
        loaded();
        const scene = turned();
        const bytes = await writeDwg(scene);
        assert.equal(turnedInDxf(writeDxf(scene)), turnedIn(scene));
        for (const rotationDeg of [Number.NaN, Number.POSITIVE_INFINITY]) await assert.rejects(writeDwg({ ...scene, layers: [{ ...scene.layers[0]!, texts: [{ ...scene.layers[0]!.texts[0]!, rotationDeg }] }] }), /rotationDeg.*finite/u);
        configureDwg({});
        return { raw: bytes, projection: { ...drawing(scene), turnedTexts: turnedIn(scene) } };
      },
    },
    "house-turned-texts": {
      subject: async () => {
        loaded();
        const scene = house();
        const bytes = await writeDwg(scene);
        assert.ok(turnedIn(scene) > 0, "the house drawing has turned texts");
        assert.equal(turnedInDxf(writeDxf(scene)), turnedIn(scene));
        configureDwg({});
        return { raw: bytes, projection: { ...drawing(scene), turnedTexts: turnedIn(scene) } };
      },
    },
    "sheet-scene": {
      subject: async () => {
        loaded();
        const scene = sheet();
        const bytes = await writeDwg(scene);
        assert.deepEqual(bytes, await writeDwg(scene));
        configureDwg({});
        return { raw: bytes, projection: { ...drawing(scene), hasSheetLayers: ["PLAN-STAFFAGE-BODY", "FRONT-STAFFAGE-BODY", "STAFFAGE-NOTE"].every((name) => scene.layers.some((layer) => layer.name === name)) } };
      },
    },
    "empty-scene": {
      subject: async () => {
        loaded();
        const bytes = await writeDwg(empty());
        configureDwg({});
        return { raw: bytes, projection: drawing(empty()) };
      },
    },
    "large-scene": {
      subject: async () => {
        loaded();
        const bytes = await writeDwg(big());
        assert.ok(bytes.length > 0x7400 * 2);
        configureDwg({});
        return { raw: bytes, projection: drawing(big()) };
      },
    },
    "refused-scenes": {
      subject: async () => {
        loaded();
        await assert.rejects(writeDwg({ ...modelScene(), units: "mm" } as unknown as ModelScene), /units must be "m"/u);
        await assert.rejects(writeDwg({ ...modelScene(), layers: [{ name: "A", aci: 7, lineweight: 25, polylines: [{ closed: false, points: [{ x: 0, y: 0 }] }], texts: [] }] }), /at least two points/u);
        configureDwg({});
        return { projection: { millimetresRefused: true, onePointRefused: true } };
      },
    },
    "progress-cancellation": {
      subject: async () => {
        loaded();
        const steps: { done: number; total: number; label: Text }[] = [];
        await writeDwg(modelScene(), { progress: (done, total, label) => steps.push({ done, total, label }) });
        assert.deepEqual(steps.map((step) => [step.done, step.total]), [[0, 1], [1, 1]]);
        assert.deepEqual(steps[0]!.label, { en: "Encoding DWG", de: "DWG wird kodiert" });
        const before = new AbortController();
        before.abort();
        await assert.rejects(writeDwg(modelScene(), { signal: before.signal }));
        const during = new AbortController();
        await assert.rejects(writeDwg(modelScene(), { signal: during.signal, progress: (done) => done === 0 && during.abort() }));
        configureDwg({ cli: async () => new TextEncoder().encode("AC1024-from-cli") });
        assert.equal((await dwgAvailability()).available, true);
        assert.equal(new TextDecoder().decode(await writeDwg(modelScene())), "AC1024-from-cli");
        configureDwg({});
        return { projection: { progress: [[0, 1], [1, 1]], cancelled: ["before", "during"], cli: true } };
      },
    },
    "missing-module": {
      subject: async () => {
        configureDwg({ wasm: new URL("file:///nonexistent/staffage_dwg.wasm") });
        const availability = await dwgAvailability();
        assert.equal(availability.available, false);
        if (availability.available) return { projection: {} };
        assert.ok(availability.missing.includes("staffage_dwg.wasm"));
        for (const [language, text] of [["en", "could not be loaded"], ["de", "konnte nicht geladen werden"]] as const) {
          assert.ok(availability.reason[language].includes(text));
          assert.ok(availability.reason[language].includes("repo ./📜️script.ts wasm"));
        }
        const failure = await writeDwg(modelScene()).catch((error: unknown) => error);
        assert.ok(failure instanceof DwgUnavailableError);
        assert.equal(failure.missing, availability.missing);
        assert.equal((failure.reason as Text).de, availability.reason.de);
        configureDwg({});
        return { projection: { available: false, named: "staffage_dwg.wasm", languages: ["en", "de"] } };
      },
    },
  },
});
