import assert from "node:assert/strict";
import { test } from "node:test";
import { JSDOM } from "jsdom";
import fixture from "./draw-export-band-fixture.json" with { type: "json" };

import { readDocumentExportBandsV1 } from "./draw-export-band.mjs";

test("the cancellation probe observes only the visible document export row and its linked progress", () => {
  const dom = new JSDOM(fixture.markup);
  const { document, HTMLElement } = dom.window;
  HTMLElement.prototype.getClientRects = function () { return this.closest("[hidden]") ? [] : [{}]; };
  try {
    assert.deepEqual(readDocumentExportBandsV1(document), [fixture.expected]);
    const button = document.getElementById(fixture.expected.id);
    button.setAttribute("aria-disabled", "true");
    document.querySelector("progress").setAttribute("value", "5");
    assert.deepEqual(readDocumentExportBandsV1(document), [{ ...fixture.expected, progress: "5", enabled: false }]);
    button.setAttribute("aria-describedby", "file-intake.8");
    assert.deepEqual(readDocumentExportBandsV1(document), []);
  } finally { dom.window.close(); }
});
