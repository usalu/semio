import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./canvas-trace-palette.json";
import * as trace from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🟦️.tsx";

test("canvas trace resolves every verdict and highlight to its design palette", () => {
  const oracle = new Database(":memory:");
  try {
    const expected = oracle.query(`select json_group_object(key, printf('#%02x%02x%02x',
      json_extract(value, '$[0]'), json_extract(value, '$[1]'), json_extract(value, '$[2]'))) as paints
      from json_each(?1)`).get(JSON.stringify(fixture)) as { paints: string };
    const { highlight, ...fill } = JSON.parse(expected.paints);
    const resolve = Reflect.get(trace, "resolveToolRunTracePalette");
    expect(typeof resolve).toBe("function");
    expect(resolve()).toEqual({ fill, highlight });
  } finally {
    oracle.close();
  }
});

test("the mounted canvas layer links the trace palette", async () => {
  const canvas = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx");
  expect(typeof canvas.ToolRunTrace2dLayer).toBe("function");
});

test("the framework shell links all registered canvas layers", async () => {
  const shell = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx");
  expect(typeof shell.FrameworkOsShell).toBe("function");
});
