// @vitest-environment jsdom
/** 🧪️ Recorded key presses through the host's keyboard handler and the typed exact slider value. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { handleGraphKeyboard, type GraphKeyboardPort } from "../../🧰️graph-core/🟦️.ts";
import { parseExactSliderValue } from "../../🖼️dag-overlays/🟦️.tsx";

const scene = { nodes: [{ id: "n", x: 0, y: 0, width: 100, height: 60, inputs: [], outputs: [] }], edges: [], selection: [], viewport: { x: 0, y: 0, zoom: 1 } };

afterEach(cleanup);

describe("node graph keyboard", () => {
  it.each(fixture.origins)("owns + on $origin composing=$composing", ({ origin, composing, zoom }) => {
    const seen: unknown[] = [];
    const port: GraphKeyboardPort = { selectedIds: () => [], focus: () => {}, select: () => {}, intent: (intent) => (seen.push(intent), true) };
    const view = render(<div role="application" onKeyDown={(event) => handleGraphKeyboard(event, true, scene, null, port, () => {}, () => {}, ((key: string) => key) as never)}><div role={origin === "canvas" ? undefined : origin} data-testid="target" /></div>);
    expect(fireEvent.keyDown(view.getByTestId("target"), { key: "+", isComposing: composing })).toBe(!zoom);
    expect(seen).toEqual(zoom ? [{ kind: "zoom", direction: 1 }] : []);
  });

  it.each(fixture.keys)("$name", ({ press, focused, accepts, intents, opened, consumed }) => {
    const seen = { intents: [] as unknown[], opened: [] as string[] };
    const port: GraphKeyboardPort = {
      selectedIds: () => [],
      focus: () => {},
      select: () => {},
      intent: (intent) => (seen.intents.push(intent), accepts),
      open: (nodeId) => (seen.opened.push(nodeId), true),
    };
    const { getByRole } = render(<div role="application" onKeyDown={(event) => handleGraphKeyboard(event, true, scene, focused, port, () => {}, () => {}, ((key: string) => key) as never)} />);
    const untouched = fireEvent.keyDown(getByRole("application"), press);
    expect(seen).toEqual({ intents, opened });
    expect(untouched).toBe(!consumed);
  });

  it.each(fixture.exactValues)("reads $text as $value", ({ text, min, max, value }) => expect(parseExactSliderValue(text, min, max)).toBe(value));
});
