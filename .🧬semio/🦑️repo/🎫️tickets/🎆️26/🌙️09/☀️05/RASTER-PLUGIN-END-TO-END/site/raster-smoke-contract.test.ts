import { expect, test } from "bun:test";
import type { Page } from "playwright";
import fixture from "./raster-smoke-contract.json" with { type: "json" };
import { verifyRasterDrawing } from "./raster-drawing-gate.ts";

for (const scenario of fixture.cases) test(scenario.mode + " " + scenario.key + " drawing retains history", async () => {
  let value = 0, pending = false, transitionReads = 0, listening = false;
  let transition: { tool: string; pending: boolean; editor: boolean } | undefined;
  const tools: string[] = [], events: string[] = [];
  const locator: any = {
    first: () => locator, filter: () => locator, or: () => locator, and: () => locator,
    getByRole: () => locator, locator: () => locator,
    isVisible: async () => true, waitFor: async () => { if (pending) pending = false; },
    press: async () => {}, click: async () => {}, focus: async () => {},
    getAttribute: async () => JSON.stringify([{ imageKey: String(value) }]),
    boundingBox: async () => ({ x: 0, y: 0, width: 100, height: 100 }),
    evaluate: async () => true,
  };
  const page = {
    locator: () => locator, getByRole: () => locator, getByText: () => locator,
    evaluate: async (fn: unknown, arg?: unknown) => {
      if (typeof fn === "string") { events.push("import"); return "fed p128x128.png 1"; }
      if (arg) { listening = true; return undefined; }
      transitionReads++; return transition;
    },
    waitForFunction: async () => { if (!transition) throw new Error("Transition listener did not capture the key"); },
    keyboard: { press: async (key: string) => {
      if (key === "e" || key === "b") { tools.push(key); if (key === "b" && scenario.mode === "rapid") pending = true; }
      if (key === scenario.key && listening) { transition = { tool: "paintEraser", pending, editor: true }; listening = false; }
      if (key === scenario.key && !pending) { value = 1; events.push("keyboard"); }
    } },
    mouse: { move: async () => {}, down: async () => {}, up: async () => { value = 2; events.push("pointer"); } },
  } as unknown as Page;
  const gate = {
    emptyExample: async () => {}, waitForImport: async () => {},
    exportPixels: async () => ({ data: Buffer.from([value, 0, 0, 255]), info: { width: 1, height: 1, channels: 4 } }),
    menu: async (_page: Page, _group: string, label: string) => { value = label === "Undo" ? 1 : 2; events.push(label); },
  };
  if (scenario.mode === "rapid") await verifyRasterDrawing(page, gate, scenario.key as "Enter" | "Space");
  else await verifyRasterDrawing(page, gate, scenario.key as "Enter" | "Space", "settled");
  expect(tools).toEqual(scenario.expectedTools);
  expect(transitionReads).toBe(scenario.transitionReads);
  expect(events).toEqual(["import", "keyboard", "pointer", "Undo", "Redo"]);
});
