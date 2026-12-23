import { expect, test } from "bun:test";
import type { Object3D } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { SOURCE_LAYER_LIST_BYTES, SOURCE_LAYER_LIST_MAXIMUM, sourceLayer, sourceLayerList, sourceLayerNames } from "../🟦️.ts";
import fixture from "./🔣️.json";
import report from "../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🗂️source-layer-report.json";

/** 📦️ The fixture document as a binary glTF, its JSON either raw UTF-8 or escaped to ASCII, over one triangle of positions. */
function glb(document: unknown, ascii: boolean): ArrayBuffer {
  const text = JSON.stringify(document);
  const json = new TextEncoder().encode(ascii ? text.replace(/[^\x00-\x7f]/g, (unit) => `\\u${unit.charCodeAt(0).toString(16).padStart(4, "0")}`) : text);
  const padded = Math.ceil(json.length / 4) * 4;
  const bytes = new Uint8Array(12 + 8 + padded + 8 + 36).fill(0x20, 20, 20 + padded);
  const view = new DataView(bytes.buffer);
  [0x46546c67, 2, bytes.length, padded, 0x4e4f534a].forEach((word, index) => view.setUint32(index * 4, word, true));
  bytes.set(json, 20);
  view.setUint32(20 + padded, 36, true);
  view.setUint32(24 + padded, 0x004e4942, true);
  new Float32Array(bytes.buffer, 28 + padded, 9).set([0, 0, 0, 1, 0, 0, 0, 1, 0]);
  return bytes.buffer;
}

const order = (draws: { layer: string; line: boolean }[]) => draws.map((draw) => JSON.stringify([draw.layer, draw.line])).sort();

for (const entry of fixture.cases) {
  test(entry.name, async () => {
    for (const ascii of [false, true]) {
      const gltf = await new GLTFLoader().parseAsync(glb(entry.gltf, ascii), "");
      const draws: { layer: string; line: boolean }[] = [];
      gltf.scene.traverse((object: Object3D & { isMesh?: boolean; isLine?: boolean }) => {
        if (object.isMesh || object.isLine) draws.push({ layer: sourceLayer(gltf.parser, object), line: object.isLine === true });
      });
      expect(order(draws)).toEqual(order(entry.draws));
      expect(new Set(draws.map((draw) => draw.layer))).toEqual(new Set(entry.layers));
      const list = sourceLayerNames(gltf.parser, gltf.scene);
      expect([...list.layers].sort()).toEqual([...entry.layers].sort());
      expect(list.truncated).toBe(false);
    }
  });
}

test("three.js renames repeated and reserved names, so the helper reads the authored ones", async () => {
  const entry = fixture.cases.find((entry) => entry.name.startsWith("duplicate"))!;
  const gltf = await new GLTFLoader().parseAsync(glb(entry.gltf, false), "");
  const objects = gltf.scene.children;
  expect(new Set(objects.map((object) => object.name)).size).toBe(objects.length);
  expect(objects.map((object) => object.userData.name)).toEqual(["Level 1/[A].b", "Level 1/[A].b", "Wall", "Wall"]);
  expect(objects.map((object) => sourceLayer(gltf.parser, object))).toEqual(objects.map((object) => object.userData.name));
});

for (const entry of fixture.lists) {
  test(entry.name, () => {
    const names = entry.names.flatMap(({ text, repeat, count }) => Array.from({ length: count }, (_, index) => text.repeat(repeat) + (count > 1 ? String(index) : "")));
    const list = sourceLayerList(names);
    expect([list.layers.length, list.truncated]).toEqual([entry.length, entry.truncated]);
    const oracle = [...new Set(names)];
    expect(list.layers).toEqual(oracle.slice(0, entry.length));
    const encoded = (names: string[]) => Buffer.byteLength(JSON.stringify(names), "utf8") - 1;
    expect(encoded(list.layers)).toBeLessThanOrEqual(SOURCE_LAYER_LIST_BYTES);
    expect(list.layers.length).toBeLessThanOrEqual(SOURCE_LAYER_LIST_MAXIMUM);
    if (entry.truncated) expect(list.layers.length === SOURCE_LAYER_LIST_MAXIMUM || encoded(oracle.slice(0, entry.length + 1)) > SOURCE_LAYER_LIST_BYTES).toBe(true);
  });
}

test("the widest report fits one retained command", () => {
  expect([SOURCE_LAYER_LIST_MAXIMUM, SOURCE_LAYER_LIST_BYTES]).toEqual([report.maximumLayers, report.maximumEncodedBytes]);
  const list = sourceLayerList(Array.from({ length: 300 }, (_, index) => "\u0001".repeat(250) + index));
  const args = { surfaceId: "s".repeat(256), windowId: "w".repeat(256), token: "f".repeat(16), layers: list.layers, truncated: list.truncated, bounds: Array.from({ length: 6 }, () => -1234567.890123456) };
  expect(Object.keys(args)).toEqual(report.argKeys);
  expect(Buffer.byteLength(JSON.stringify(args), "utf8")).toBeLessThan(report.commandRawBytes);
});
