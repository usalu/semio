import { expect, test } from "bun:test";
import fixture from "./🔣️.json" with { type: "json" };
import { componentCoreExtentsV1, requireComponentCoreBoundsV1 } from "../🟦️.ts";

test("a core is measured like the engine sees it", () => {
  const module = new Uint8Array(fixture.module);
  expect(WebAssembly.validate(module)).toBe(true);
  expect(componentCoreExtentsV1(module)).toEqual([{ bytes: module.length, functions: fixture.functions }]);
  const component = new Uint8Array([0, 97, 115, 109, 13, 0, 1, 0, 1, module.length, ...module]);
  expect(componentCoreExtentsV1(component)).toEqual([{ bytes: module.length, functions: fixture.functions }]);
});

test("a core no browser or optimizer takes ends the build", () => {
  for (const row of fixture.refusals) {
    const call = () => requireComponentCoreBoundsV1([row.core], row.optimizerBytes);
    if (row.refused) expect(call, row.name).toThrow(`${row.core.bytes} bytes and ${row.core.functions} functions`);
    else expect(call, row.name).not.toThrow();
  }
});
