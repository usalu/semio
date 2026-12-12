/** 🖱️ Tests authored Chrome input gestures with fixture bytes and Ajv. */
import { createRequire } from "node:module";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./chrome-input.schema.json";
import fixtures from "./chrome-input.cases.json";
import { driveProcessChromeInput, processChromeKey, readProcessChromeInput, requireProcessChromeWorldDrop } from "./chrome-input.ts";

import world from "./process-actions-world.json";
import worldCases from "./chrome-world.cases.json";

const validate = new Ajv().compile(schema);

test("authored pointer and wheel input dispatch through the native mouse driver", async () => {
  for (const fixture of fixtures) {
    expect(validate(fixture.input)).toBe(true);
    const calls: unknown[][] = [];
    await driveProcessChromeInput(JSON.stringify(fixture.input), {
      async move(x, y) { calls.push(["move", x, y]); },
      async down({ button }) { calls.push(["down", button]); },
      async up({ button }) { calls.push(["up", button]); },
      async wheel(x, y) { calls.push(["wheel", x, y]); },
    }, async duration => { calls.push(["wait", duration]); });
    expect(calls).toEqual(fixture.calls);
  }
});

test("unsupported sources and unknown actions are refused before issuing input", () => {
  for (const candidate of [
    [],
    fixtures.map(row => row.input[0]),
    [{ type: "key", id: "keys", actions: [] }],
    [{ ...fixtures[0]!.input[0], actions: [{ type: "pointerDown", button: 4 }] }],
  ]) {
    expect(validate(candidate)).toBe(false);
    expect(() => readProcessChromeInput(JSON.stringify(candidate))).toThrow("Invalid authored Chrome input");
  }
  expect(() => readProcessChromeInput("not JSON")).toThrow("Invalid authored Chrome input");
  const source = fixtures[0]!.input[0]!;
  expect(() => readProcessChromeInput(JSON.stringify([{ ...source, actions: [{ type: "pointerDown", button: 0 }] }]))).toThrow("Unreleased Chrome input button");
});

test("World arrow keys agree with Playwright's own WebDriver keyboard translation", async () => {
  const oracle = createRequire(import.meta.url).resolve("playwright-core/lib/coreBundle");
  const source = await Bun.file(oracle).text();
  const webDriverKeys = new Map(Array.from(source.matchAll(/case "(ArrowLeft|ArrowRight)":\s+return "\\u(E[0-9A-F]{3})";/gu), ([, name, hex]) => [String.fromCodePoint(Number.parseInt(hex!, 16)), name]));
  const rawKeys = new Set(world.flatMap(step => step.keys ?? []).filter(key => /^[\uE000-\uF8FF]$/u.test(key)));
  for (const { authored, playwright } of worldCases.keys) {
    expect(processChromeKey(authored)).toBe(playwright);
    if (!rawKeys.delete(authored)) continue;
    expect(webDriverKeys.get(authored)).toBe(playwright);
  }
  expect([...rawKeys]).toEqual([]);
});

test("World drag evidence requires a trusted drop event", () => {
  for (const { trustedEvents, passed } of worldCases.drops) {
    if (passed) {
      expect(requireProcessChromeWorldDrop(trustedEvents)).toEqual({ transport: "native", trustedEvents });
    } else {
      expect(() => requireProcessChromeWorldDrop(trustedEvents)).toThrow("World timeline drag did not produce a trusted drop");
    }
  }
});
