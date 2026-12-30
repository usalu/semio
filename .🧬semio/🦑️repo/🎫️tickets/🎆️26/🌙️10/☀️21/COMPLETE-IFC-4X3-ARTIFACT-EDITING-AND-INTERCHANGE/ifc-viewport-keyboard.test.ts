import { expect, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import cases from "./ifc-viewport-keyboard-cases.json";
import schema from "./ifc-viewport-keyboard.schema.json";

const source = process.env.IFC_VIEWPORT_KEYBOARD_SOURCE ?? "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/viewport-input.ts";
const { connectViewportInput, initialCamera } = await import(resolve(source));

test("keyboard fixtures follow the portable contract", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
});

for (const row of cases) test(row.id, () => {
  const dom = new JSDOM("<canvas></canvas>");
  try {
    const canvas = dom.window.document.querySelector("canvas")!;
    const original = { ...initialCamera, zoom: 2, panX: 1, panY: 1 };
    const camera = { ...original };
    let draws = 0;
    connectViewportInput(canvas, camera, () => { draws++; }, () => {}, () => {});
    const input = new dom.window.KeyboardEvent("keydown", {
      key: row.key,
      cancelable: true,
      shiftKey: row.modifier === "shift",
      ctrlKey: row.modifier === "ctrl",
      metaKey: row.modifier === "meta",
      altKey: row.modifier === "alt",
      isComposing: row.modifier === "compose",
    });
    if (row.modifier === "handled") input.preventDefault();
    const available = canvas.dispatchEvent(input);
    const change = camera.yaw !== original.yaw ? "orbit" :
      camera.zoom === 1 ? "fit" :
      camera.zoom !== original.zoom ? "zoom" :
      camera.panX !== original.panX ? "pan" : "delegate";
    expect(change, row.id).toBe(row.effect);
    expect(draws, row.id).toBe(row.effect === "delegate" ? 0 : 1);
    expect(available, row.id).toBe(row.effect === "delegate" && row.modifier !== "handled");
  } finally { dom.window.close(); }
});
