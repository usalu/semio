/** 🧱️ Subject of the DWG container: the Rust writer reached through its wasm module writes scenes that stress its checksums, compression, bit codes and JSON reader, and hands the files to ezdwg (🐍️.py) as raw output.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the ezdwg oracle
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { ModelScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { configureDwg, writeDwg } from "../../🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { ensureDwgWasm, modelScene } from "../🧰️support/🧰️.ts";

const FIXED_OBJECTS = 36;
const PAGE = 0x7400;
type Point = { x: number; y: number };
type Layer = ModelScene["layers"][number];

const sheet = (): ModelScene => JSON.parse(readFileSync(new URL("../../🧫️fixtures/📑️sheet-model-scene/🔣️.json", import.meta.url), "utf8")) as ModelScene;
const scene = (layers: Layer[]): ModelScene => ({ ...modelScene(), layers });
const layer = (name: string, polylines: Layer["polylines"], texts: Layer["texts"] = []): Layer => ({ name, aci: 3, lineweight: 25, polylines, texts });
const line = (points: Point[], closed = false): Layer["polylines"][number] => ({ closed, points });

const points = (scene: ModelScene): Point[] => scene.layers.flatMap((item) => [...item.polylines.flatMap((polyline) => polyline.points), ...item.texts.map((text) => text.at)]);
const extent = (values: number[], pick: (...numbers: number[]) => number, empty: number): number => (values.length === 0 ? empty : pick(...values));

const container = (scene: ModelScene) => {
  const all = points(scene);
  const [xs, ys] = [all.map((point) => point.x), all.map((point) => point.y)];
  const polylines = scene.layers.reduce((sum, item) => sum + item.polylines.length, 0);
  const texts = scene.layers.reduce((sum, item) => sum + item.texts.length, 0);
  return {
    version: "AC1024",
    units: "meters",
    header: {
      insunits: 6,
      lunits: 2,
      luprec: 4,
      textsize: 2.5,
      ltscale: 1,
      extmin: [extent(xs, Math.min, 1e20), extent(ys, Math.min, 1e20), all.length === 0 ? 1e20 : 0],
      extmax: [extent(xs, Math.max, -1e20), extent(ys, Math.max, -1e20), all.length === 0 ? -1e20 : 0],
    },
    objects: FIXED_OBJECTS + scene.layers.length + polylines + texts,
    recordsSized: true,
    types: { LAYER: true, LWPOLYLINE: polylines > 0, TEXT: texts > 0 },
    polylines,
    texts: texts,
  };
};

const written = async (scene: ModelScene): Promise<Uint8Array> => {
  configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
  const bytes = await writeDwg(scene);
  configureDwg({});
  assert.equal(new TextDecoder().decode(bytes.subarray(0, 6)), "AC1024");
  return bytes;
};

const large = (): ModelScene =>
  scene([layer("BIG", Array.from({ length: 4000 }, (_, index) => line(Array.from({ length: 6 }, (__, step) => ({ x: index * 0.013 + step * 0.0071, y: step * step * 0.0003 - index * 0.002 })), index % 2 === 0)))]);

const MAGNITUDES = [0, 1, -1, 0.1, 412_148_564_080, 1e20, -1e-9, Math.PI, 2.5, 1.0000000001];
const random = (seed: number) => {
  let state = seed;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state;
  };
};

const coordinates = (): ModelScene => {
  const next = random(3);
  const value = (): number => {
    const r = next();
    const base = MAGNITUDES[r % 10]!;
    return r % 3 === 0 ? base : base * (1 + (r % 1000) * 1e-12);
  };
  return scene([layer("BITS", Array.from({ length: 200 }, () => line(Array.from({ length: 20 }, () => ({ x: value(), y: value() })))))]);
};

const TEXTS = ['quote " and backslash \\', "tab\tand accent é ü ß", "surrogate pair \u{1F600} and 中文", "slash / and brace {}", "plain"];
const POSITIONS: Point[] = [{ x: 1e-7, y: 2.5e-8 }, { x: 1.5e21, y: -3e19 }, { x: 12345.678e-3, y: 0.5e1 }, { x: -0.25, y: 1e0 }, { x: 4e2, y: 1e-3 }];
const texts = (): ModelScene => scene([layer("TEXTS", [], TEXTS.map((text, index) => ({ text, at: POSITIONS[index]!, heightM: 0.1 + index * 0.05 })))]);

const raw = async (model: ModelScene, projection: Record<string, unknown>) => ({ raw: await written(model), projection });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "container-model": { subject: async () => raw(modelScene(), container(modelScene())) },
    "container-sheet": { subject: async () => raw(sheet(), container(sheet())) },
    "container-empty": { subject: async () => raw(scene([]), container(scene([]))) },
    "container-large": {
      subject: async () => {
        const model = large();
        const result = await raw(model, container(model));
        assert.ok(result.raw.length > PAGE * 3);
        return result;
      },
    },
    "bit-codes": {
      subject: async () => {
        const model = coordinates();
        return raw(model, { polylines: model.layers[0]!.polylines.map((polyline) => polyline.points.map((point) => [point.x, point.y])) });
      },
    },
    "json-text": {
      subject: async () => {
        const model = texts();
        return raw(model, { texts: model.layers[0]!.texts.map((text) => ({ text: text.text, at: [text.at.x, text.at.y], height: text.heightM })) });
      },
    },
  },
});
