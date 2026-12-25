// @vitest-environment jsdom
/** 🧪️ The key intents against the shared table, driven through real keyboard events dispatched by testing-library. */

import { fireEvent } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { disableToggleRows, graphKeyIntent, previewToggleArgs } from "../🟦️.ts";

describe("node graph keys", () => {
  it.each(fixture.presses)("$press", ({ press, intent }) => {
    const target = document.createElement("div");
    let seen: unknown = "unheard";
    target.addEventListener("keydown", (event) => (seen = graphKeyIntent(event)));
    fireEvent.keyDown(target, press);
    expect(seen).toEqual(intent);
  });

  it.each(fixture.previewToggles)("$name", ({ off, targets, value }) => {
    const oracle = targets.length === 0 ? null : targets.some((id) => !off.includes(id));
    expect(oracle).toEqual(value);
    expect(previewToggleArgs(JSON.stringify(off), targets)?.value ?? null).toEqual(value);
  });

  it.each(fixture.disableToggles)("disable $targets", ({ widgets, targets, value, nodes }) => {
    const oracle = widgets.filter((widget) => targets.includes(widget.id) && (widget.kind === "cluster" || (widget.kind === "neuron" && widget.neuronKind !== "input" && widget.neuronKind !== "output")));
    expect(oracle.map((widget) => widget.id)).toEqual(nodes);
    if (nodes.length) expect(String(oracle.some((widget) => (widget.params as { $disabled?: boolean } | undefined)?.$disabled !== true))).toEqual(value);
    expect(disableToggleRows(JSON.stringify({ widgets }), targets)).toEqual(nodes.map((nodeId) => ({ operation: "setNodeParam", nodeId, key: "disabled", value })));
  });
});
