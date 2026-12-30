import { describe, expect, it } from "bun:test";
import { JSDOM } from "jsdom";

const window = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" }).window;
Object.defineProperty(globalThis, "window", { value: window, configurable: true });
Object.defineProperty(globalThis, "document", { value: window.document, configurable: true });
Object.defineProperty(globalThis, "navigator", { value: window.navigator, configurable: true });
Object.defineProperty(globalThis, "HTMLElement", { value: window.HTMLElement, configurable: true });

describe("empty canvas accessibility", () => {
  it("adds and removes its description without disturbing other descriptions", async () => {
    const { CanvasEmptyHintV1 } = await import("../🟦️.tsx");
    const { render, cleanup } = await import("@testing-library/react/pure");
    const element = document.createElement("div");
    element.setAttribute("aria-describedby", "existing");
    document.body.appendChild(element);
    const view = render(<CanvasEmptyHintV1 layersJson="[]" surface={{ current: element }} />);
    const hint = view.container.querySelector("[role=status]")!;
    expect(element.getAttribute("aria-describedby")!.split(" ")).toEqual(["existing", hint.id]);
    view.unmount();
    expect(element.getAttribute("aria-describedby")).toBe("existing");
    cleanup();
    element.remove();
  });
});
