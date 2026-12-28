import { expect, test } from "bun:test";
import Ajv from "ajv";
import { fileDropPortV1 } from "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import schema from "../🔣️.json";
import drop from "./🧫️fixtures/🛬️file-drop.json";
import fixture from "./🧫️fixtures/🔣️.json";

const validate = new Ajv().compile(schema);
const encoder = new TextEncoder();

type Callback = { args: Record<string, unknown>; repeat?: { text: string; count: number } };

const payload = ({ args, repeat }: Callback) => (repeat ? { ...args, payload: repeat.text.repeat(repeat.count) } : args);

test("a callback is accepted when the picker schema holds and the payload fits the GeoJSON byte limit", () => {
  for (const callback of fixture.callbacks) {
    const input = payload(callback as Callback);
    const bytes = typeof input.payload === "string" ? encoder.encode(input.payload).length : 0;
    expect(validate(input) && bytes <= fixture.limits.geoJsonBytes).toBe(callback.accepted);
  }
});

test("each wire envelope holds one file with every byte escaped", () => {
  expect(fixture.limits.wireBytes).toBe(2 * fixture.limits.geoJsonBytes + 4096);
  expect(fixture.limits.terrainFileWireBytes).toBe(Math.ceil(fixture.limits.tileBytes / 3) * 4 + 256 + 8192);
  expect(fixture.limits.terrainFileWireBytes).toBeGreaterThan(2 * fixture.limits.elevationBytes);
  expect(new Set(fixture.fileActions).size).toBe(fixture.fileActions.length);
});

const dropApp = {
  commands: drop.ports.map((port) => ({ id: port.command, args: [{ id: "fileDrop", schema: { options: port.accept.map((value) => ({ value })) } }, { id: "fileDropBytes", schema: { max: port.maximumBytes } }, ...(port.readAs === "text" ? [{ id: "fileDropText", schema: {} }] : [])] })),
} as unknown as Parameters<typeof fileDropPortV1>[0];

test("each dropped file goes to the command that imports its format", () => {
  for (const file of drop.files) {
    const port = drop.ports.find((entry) => entry.command === file.command);
    expect(fileDropPortV1(dropApp, { name: file.name, type: "" })).toEqual(port && { action: port.command, accept: port.accept, maximumBytes: port.maximumBytes, ...(port.readAs === "text" ? { readAs: "text" } : {}) });
  }
});
