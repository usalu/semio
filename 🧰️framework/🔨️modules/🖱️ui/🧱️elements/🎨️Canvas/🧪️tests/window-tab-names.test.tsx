/** 🗂️ Every control of a window tab is named with its window, so no two read alike. */
import * as React from "react";
import { Canvas, Mode } from "@semio-tech/ui-react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";

afterEach(cleanup);

it("names each close and focus button after its window", () => {
  const titles = ["Floor plan", "Grundriss"];
  const windows = titles.map((title, index) => ({ id: `window-${index}`, title, iconId: "app-window" as const, children: <div /> }));
  const layout = { kind: "stack" as const, activeWindowId: "window-0", children: windows.map(({ id }) => ({ kind: "window" as const, windowKindId: id, corner: "topLeft" as const })) };
  const { container } = render(<Canvas><Mode windows={windows} activeWindowId="window-0" layout={layout} showMaximize /></Canvas>);
  for (const slot of ["mode-dock-tab-close", "mode-dock-tab-focus"]) {
    const names = [...container.querySelectorAll(`[data-slot="${slot}"]`)].map((button) => button.getAttribute("aria-label") ?? "");
    expect(names, slot).toHaveLength(titles.length);
    names.forEach((name, index) => expect(name, slot).toContain(titles[index]!));
  }
});
