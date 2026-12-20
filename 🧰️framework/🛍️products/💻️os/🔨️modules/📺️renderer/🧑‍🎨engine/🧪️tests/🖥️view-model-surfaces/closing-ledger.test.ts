// @vitest-environment node
import { expect, test } from "vitest";
import { rendererResidentLedger } from "@semio-tech/framework-canvas-ts/renderer-resident";
import fixture from "../../💾️resident/🧪️tests/🧫️fixtures/🔣️.json";

test("RendererResidentComposition never replaces a closing composition ledger", () => {
  const ledger = rendererResidentLedger();
  ledger.beginClose();
  expect(rendererResidentLedger()).toBe(ledger);
  const close = ledger.closeStep({ maxItems: 1, maxBytes: 256 });
  const retained = rendererResidentLedger();
  const admission = retained.prepareAdmission({}, "data", { maxItems: 1, maxBytes: 296 });

  expect({
    same: ledger === retained,
    terminal: ledger.terminalIsEmpty(),
    result: close.kind,
    admission: admission.kind,
  }).toEqual({ same: !fixture.replacesClosingLedger, terminal: true, result: "complete", admission: "rejected" });
});
