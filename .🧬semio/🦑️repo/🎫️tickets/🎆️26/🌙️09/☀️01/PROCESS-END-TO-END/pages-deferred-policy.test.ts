import { expect, test } from "bun:test";
import fixture from "./pages-deferred-policy.json";
import { selectDeferredWorkshopPart } from "./pages-deferred-policy.ts";
test("requires a distinct concrete Workshop part", () => {
  expect(selectDeferredWorkshopPart(fixture.files)).toBe(fixture.expected);
  expect(() => selectDeferredWorkshopPart([])).toThrow();
  expect(selectDeferredWorkshopPart([{ path: "/%F0%9F%8F%99%EF%B8%8Fprocess-extension-concrete/a.wasm", load: "on-demand", parts: [{ path: "/encoded-part", bytes: 1 }] }])).toBe("/encoded-part");
  expect(() => selectDeferredWorkshopPart([{ path: "/process-extension-concrete/a", load: "on-demand", parts: [{ path: "/empty", bytes: 0 }] }])).toThrow();
  expect(() => selectDeferredWorkshopPart([{ path: "/process-extension-concrete/a", load: "on-demand", parts: [{ path: "/same", bytes: 1 }] }, { path: "/boot", load: "startup", parts: [{ path: "/same", bytes: 1 }] }])).toThrow();
});
