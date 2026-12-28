import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Panel } from "../../🟦️.tsx";
import { Pane, PaneHost } from "../../../📌️WindowPane/🟦️.tsx";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
import type { Anchor } from "../../../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import fixture from "../../../↔️ResizeHandle/🧪️tests/resize.json";

afterEach(cleanup);

describe.each(["panel", "pane"])("%s resize", (kind) => {
  it.each(fixture.cases)("$anchor $side supports pointer and keyboard resizing", ({ anchor, direction, next, index, overshoot, limit }) => {
    const changed = vi.fn();
    const props = { anchor: anchor as Anchor, size: fixture.initial, minSize: fixture.min, maxSize: fixture.max, onSizeChange: changed };
    const view = render(kind === "panel"
      ? <Panel {...props} visible tabs={[{ kind: "leaf", id: "edit", name: "Edit", icon: () => null, trees: [] }]} />
      : <PaneHost><Pane {...props} id="edit" icon="app-window" label={uiDataLabel("Edit")} folded={false}>Edit</Pane></PaneHost>);
    const handle = view.getAllByRole("separator", { name: /Edit/ })[index]!;
    expect(handle.tabIndex).toBe(0);
    expect(handle.getAttribute("aria-orientation")).toBe("vertical");
    expect(handle.getAttribute("aria-valuenow")).toBe(String(fixture.initial));
    for (const [key, width] of [[direction, next], ["Home", fixture.min], ["End", fixture.max]] as const) {
      expect(fireEvent.keyDown(handle, { key })).toBe(false);
      expect(changed).toHaveBeenLastCalledWith(width);
    }
    expect(fireEvent.keyDown(handle, { key: "Escape" })).toBe(true);
    expect(fireEvent.keyDown(handle, { key: direction, ctrlKey: true })).toBe(true);
    expect(changed).toHaveBeenCalledTimes(3);
    handle.setPointerCapture = vi.fn();
    const drag = (name: string, clientX: number) => fireEvent(handle, new MouseEvent(name, { bubbles: true, clientX }));
    drag("pointerdown", 10);
    drag("pointermove", 10 + overshoot);
    expect(changed).toHaveBeenLastCalledWith(limit);
    drag("pointercancel", 10 + overshoot);
    drag("pointermove", 10);
    expect(changed).toHaveBeenCalledTimes(4);
  });
});
