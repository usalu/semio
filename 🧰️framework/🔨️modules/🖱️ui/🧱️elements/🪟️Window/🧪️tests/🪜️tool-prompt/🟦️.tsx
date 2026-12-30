/** 🪜️ A running tool's step, values and keys stay in the viewport without any open panel. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { isToolValueOption, WindowToolBand, WindowToolPrompt } from "../../🟦️.tsx";
import { interactiveActiveFillClass } from "../../../../🔨️modules/🖱️interaction-presentation/🟦️.ts";
import layout from "../🧫️fixtures/tool-values.json";
import toolSteps from "../🧫️fixtures/🪜️tool-step/🔣️.json";

const written = (text: string) => ({ kind: "text" as const, text });
const press = vi.fn();
const engagement = {
  sessionActive: true,
  options: [
    { id: "plane", icon: written("Grundebene (XY)") },
    { id: "radius", icon: written("Radius: 1,086 m"), onPress: press },
  ],
  status: [
    { id: "engagement-step", content: "Schritt: Nach außen ziehen und den oberen Radius anklicken" },
    { id: "keys", content: "x Esc Abbrechen · u ⌫ Einen Schritt zurück" },
    { id: "engagement-result", content: "Prüfung" },
  ],
};

describe("tool prompt", () => {
  afterEach(cleanup);

  it("groups translated values into adjacent cells and preserves their order", () => {
    const options = layout.values.map((text, index) => ({ id: String(index), icon: written(text), onPress: press }));
    const view = render(<WindowToolPrompt engagement={{ ...engagement, options }} />);
    const cells = view.container.querySelectorAll('[data-shared-border-wrap] > button[data-shared-border-cell]');
    expect(Array.from(cells, cell => cell.textContent)).toEqual(layout.values);
  });

  it("shows the step, the written value and the keys", () => {
    const view = render(<WindowToolPrompt engagement={engagement} />);
    const prompt = view.container.querySelector('[data-slot="window-tool-step"]')!;
    expect(prompt.textContent).toContain("Schritt: Nach außen ziehen");
    expect(prompt.textContent).toContain("x Esc Abbrechen");
    expect(prompt.textContent).not.toContain("Prüfung");
    expect(prompt.textContent).not.toContain("Grundebene");
    fireEvent.click(view.getByRole("button", { name: "Radius: 1,086 m" }));
    expect(press).toHaveBeenCalledTimes(1);
  });

  it("stacks a result above the step in the same box, so neither covers the other", () => {
    const view = render(<WindowToolPrompt engagement={engagement} result="✗ Die Operation ergab eine leere Form" />);
    const box = view.container.querySelector('[data-slot="window-tool-step"]')!;
    expect([...box.children].slice(0, 2).map((child) => child.getAttribute("data-slot"))).toEqual(["window-tool-step-result", "window-tool-step-text"]);
    expect(box.firstElementChild!.textContent).toBe("✗ Die Operation ergab eine leere Form");
  });

  it("shows nothing while no tool runs", () => {
    const view = render(<WindowToolPrompt engagement={{ ...engagement, sessionActive: false }} />);
    expect(view.container.innerHTML).toBe("");
  });

  it("keeps one band of one height under the drawing, running or not, so the view never moves", () => {
    const view = render(<WindowToolBand />);
    const sizes = () => [view.container.querySelector('[data-slot="window-tool-band"]')!, view.container.querySelector('[data-slot="window-tool-band"] > div')!].map((element) => [element.className, element.getAttribute("style")]);
    const idle = sizes();
    view.rerender(<WindowToolBand engagement={engagement} />);
    expect(sizes()).toEqual(idle);
    expect(view.container.querySelector('[data-slot="window-tool-band"] [data-slot="window-tool-step"]')).not.toBeNull();
    view.rerender(<WindowToolBand engagement={{ ...engagement, sessionActive: false }} result="Fläche 2 m²" />);
    expect(sizes()).toEqual(idle);
    expect(view.container.textContent).toBe("Fläche 2 m²");
  });

  it("is one line under the drawing in a wide window, where the keys give up their room first and nothing is lost", () => {
    const view = render(<WindowToolBand engagement={engagement} />);
    const line = view.container.querySelector('[data-slot="window-tool-step"]')!;
    expect(line.getAttribute("title")).toBe("Schritt: Nach außen ziehen und den oberen Radius anklicken · Radius: 1,086 m · x Esc Abbrechen · u ⌫ Einen Schritt zurück");
    expect(line.textContent).toContain("u ⌫ Einen Schritt zurück");
    expect(line.querySelector('[data-slot="window-tool-step-row"]')!.className).toContain("@lg:shrink-[1000]");
    expect(line.querySelector('[data-slot="window-tool-value"]')!.className).toContain("shrink-0");
    expect(view.container.querySelector('[data-slot="window-tool-band"] > div')!.className).toContain("@lg:static @lg:h-6");
  });

  it("lets a pointer hit a compact value while the rest of the overlay passes through", () => {
    const view = render(<WindowToolBand engagement={engagement} />);
    expect(view.container.querySelector('[data-slot="window-tool-band"] > div')!.className).toMatch(/^pointer-events-none absolute /);
    expect(view.container.querySelector('[data-slot="window-tool-value"]')!.classList.contains("pointer-events-auto")).toBe(true);
    expect(view.container.querySelector('[data-slot="window-tool-step"]')!.className).not.toMatch(/(^| )pointer-events-auto/);
  });

  it("shows and announces the selected tool value", () => {
    const { label, selectionStates } = toolSteps.valueControl;
    for (const state of selectionStates) {
      const option = { id: "diameter", icon: written(label), pressed: "pressed" in state ? state.pressed : undefined, onPress: press };
      const view = render(<WindowToolPrompt engagement={{ ...engagement, options: [option] }} />);
      try {
        const button = view.getByRole("button", { name: label });
        expect(button.getAttribute("aria-pressed")).toBe(state.ariaPressed);
        expect(button.getAttribute("data-state")).toBe(state.dataState);
        expect(interactiveActiveFillClass.split(" ").every(name => button.classList.contains(name))).toBe(state.highlighted);
      } finally { view.unmount(); }
    }
  });

  it("counts a written value and not an axis pair", () => {
    expect(isToolValueOption(engagement.options[1]!)).toBe(true);
    expect(isToolValueOption(engagement.options[0]!)).toBe(false);
    expect(isToolValueOption({ icon: "box" })).toBe(false);
  });
});
