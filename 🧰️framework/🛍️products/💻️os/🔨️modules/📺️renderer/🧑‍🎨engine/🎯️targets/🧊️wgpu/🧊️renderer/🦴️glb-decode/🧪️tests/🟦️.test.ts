import { Box3, Line, LineLoop, LineSegments } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { authoredLineSegments } from "../../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📏️authored-lines/🟦️.ts";
import lineFixture from "./authored-lines.json";
import lineSchema from "./authored-lines.schema.json";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import fixture from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

test("the authored base GLB fits the accessor and view schema tables", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const relative = "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🧱️bases/⬛️plain-shape/🧊️base.glb";
  let root = import.meta.dir;
  while (!existsSync(resolve(root, relative)) && dirname(root) !== root) root = dirname(root);
  const asset = readFileSync(resolve(root, relative));
  expect(asset.subarray(0, 4).toString()).toBe("glTF");
  const length = asset.readUInt32LE(12);
  const json = JSON.parse(asset.subarray(20, 20 + length).toString());
  expect(json.accessors.length).toBe(fixture.accessors);
  expect(json.bufferViews.length).toBe(fixture.bufferViews);
  expect(json.meshes.reduce((sum: number, mesh: { primitives: unknown[] }) => sum + mesh.primitives.length, 0)).toBe(fixture.primitives);
  const source = readFileSync(resolve(import.meta.dir, "../🔤️json-lexer-and-schema-types/🦀️.rs"), "utf8");
  const capacity = Number(source.match(/GLB_SCHEMA_ACCESSOR_VIEW_CAPACITY: usize = (\d+)/)?.[1]);
  expect(capacity).toBe(fixture.capacity);
  expect(capacity).toBeGreaterThanOrEqual(Math.max(json.accessors.length, json.bufferViews.length));
});

test("authored GLB line modes use glTF index order and the actual Three scene bounds", async () => {
  expect(new Ajv().validate(lineSchema, lineFixture)).toBe(true);
  for (const { mode, indices, segments } of lineFixture.cases) {
    const positions = new Float32Array(lineFixture.positions.flat());
    const indexData = new Uint16Array(indices ?? []);
    const buffer = Buffer.concat([Buffer.from(positions.buffer), Buffer.from(indexData.buffer)]);
    const views = [{ buffer: 0, byteLength: positions.byteLength }, { buffer: 0, byteOffset: positions.byteLength, byteLength: indexData.byteLength }];
    const accessors = [
      { bufferView: 0, componentType: 5126, count: lineFixture.positions.length, type: "VEC3", min: [0, 0, -1], max: [2, 1, 0] },
      { bufferView: 1, componentType: 5123, count: indexData.length, type: "SCALAR" },
    ];
    const gltf = {
      asset: { version: "2.0" },
      buffers: [{ byteLength: buffer.byteLength }],
      bufferViews: indices ? views : views.slice(0, 1),
      accessors: indices ? accessors : accessors.slice(0, 1),
      meshes: [{ primitives: [{ mode, attributes: { POSITION: 0 }, ...(indices && { indices: 1 }) }] }],
      nodes: [{ mesh: 0, translation: lineFixture.translation }],
      scenes: [{ nodes: [0] }],
      scene: 0,
    };
    const json = Buffer.from(JSON.stringify(gltf).padEnd(Math.ceil(JSON.stringify(gltf).length / 4) * 4));
    const padding = Buffer.alloc((4 - buffer.byteLength % 4) % 4);
    const header = Buffer.alloc(20);
    header.write("glTF");
    header.writeUInt32LE(2, 4);
    header.writeUInt32LE(28 + json.length + buffer.length + padding.length, 8);
    header.writeUInt32LE(json.length, 12);
    header.write("JSON", 16);
    const binHeader = Buffer.alloc(8);
    binHeader.writeUInt32LE(buffer.length + padding.length);
    binHeader.write("BIN\0", 4);
    const binary = Uint8Array.from(Buffer.concat([header, json, binHeader, buffer, padding])).buffer;
    const { scene } = await new GLTFLoader().parseAsync(binary, "");
    const line = scene.children[0];
    expect(line).toBeInstanceOf(mode === 1 ? LineSegments : mode === 2 ? LineLoop : Line);
    if (!(line instanceof Line)) throw new Error("expected an authored line object");
    const count = line.geometry.index?.count ?? line.geometry.getAttribute("position").count;
    const order = Array.from({ length: count }, (_, n) => line.geometry.index?.getX(n) ?? n);
    const actual = mode === 1
      ? order.filter((_, n) => n % 2 === 0).map((vertex, n) => [vertex, order[n * 2 + 1]])
      : order.slice(0, mode === 2 ? count : count - 1).map((vertex, n) => [vertex, order[(n + 1) % count]]);
    expect(actual).toEqual(segments);
    expect<unknown>([...authoredLineSegments(line)]).toEqual(actual);
    expect(new Box3().setFromObject(line).min.toArray()).toEqual([3, -2, 4]);
  }
});
