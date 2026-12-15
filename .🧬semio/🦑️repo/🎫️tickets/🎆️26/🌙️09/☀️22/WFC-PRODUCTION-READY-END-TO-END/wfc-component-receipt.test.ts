import { expect, test } from "bun:test";
import { assertWfcMaterializedComponent, numberedWfcStageRevision } from "./wfc-component-receipt.ts";

test("only numbered stages require the matching native component", () => {
  expect(numberedWfcStageRevision("wfc-browser-r7")).toBe("r7");
  expect(numberedWfcStageRevision("wfc-browser-r12")).toBe("r12");
  expect(numberedWfcStageRevision("wfc-browser")).toBeUndefined();
  expect(numberedWfcStageRevision("wfc-browser-r0")).toBeUndefined();
  expect(numberedWfcStageRevision("wfc-browser-r7-old")).toBeUndefined();
  expect(() => assertWfcMaterializedComponent("actual", "actual")).not.toThrow();
  expect(() => assertWfcMaterializedComponent("other", "actual")).toThrow();
  expect(() => assertWfcMaterializedComponent(undefined, "actual")).toThrow();
});
