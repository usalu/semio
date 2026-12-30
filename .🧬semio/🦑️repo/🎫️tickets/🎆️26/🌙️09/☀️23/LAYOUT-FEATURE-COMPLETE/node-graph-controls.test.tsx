import test from "node:test";
import assert from "node:assert/strict";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { SharedBorderRow } from "@semio-tech/ui-react";
import { GraphControls } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️controls/🟦️.tsx";
import fixture from "./node-graph-controls-fixture.json" with { type: "json" };

test(fixture.name, () => {
  const sections = fixture.sections.map(({ id, control }) => (
    <SharedBorderRow framed={false} key={id} data-control-section={id}>
      <button type="button">{control}</button>
    </SharedBorderRow>
  ));
  const markup = renderToStaticMarkup(<GraphControls>{sections}</GraphControls>);
  const { window } = new JSDOM(markup);
  try {
    const region = window.document.querySelector("[data-graph-controls]");
    assert.ok(region);
    assert.equal(window.document.querySelectorAll("[data-shared-border-frame]").length, 1);
    assert.ok(region.hasAttribute("data-shared-border-frame"));
    assert.deepEqual([...region.querySelectorAll("[data-control-section]")].map(section => ({
      id: section.getAttribute("data-control-section"),
      control: section.querySelector("button")?.textContent,
    })), fixture.sections);
  } finally {
    window.close();
  }
});
