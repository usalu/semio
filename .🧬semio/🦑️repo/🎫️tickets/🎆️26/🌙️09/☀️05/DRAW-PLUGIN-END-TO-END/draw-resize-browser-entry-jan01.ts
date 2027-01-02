/** 🪟️ Mounts the authored Window so a browser can deliver real resize events. */
import * as React from "react";
import { createRoot } from "react-dom/client";
import { Window } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx";
import { publishShellChromePanelBox } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
export function mountDrawResize(root: HTMLElement) {
  publishShellChromePanelBox(undefined, "probe", "bottom-left", { left: 0, top: 320, right: 380, bottom: 450 });
  createRoot(root).render(React.createElement(Window, {
    id: "resize-probe", fill: true, measures: React.createElement("p", null, "Window Options"),
    children: React.createElement("div", { style: { height: 400 } }, "Body"),
  }));
}
