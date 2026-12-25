/** 🪜️ A running tool's step, values and keys stay in the viewport without any open panel. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { isToolValueOption, WindowToolPrompt } from "../../🟦️.tsx";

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

  it("shows nothing while no tool runs", () => {
    const view = render(<WindowToolPrompt engagement={{ ...engagement, sessionActive: false }} />);
    expect(view.container.innerHTML).toBe("");
  });

  it("counts a written value and not an axis pair", () => {
    expect(isToolValueOption(engagement.options[1]!)).toBe(true);
    expect(isToolValueOption(engagement.options[0]!)).toBe(false);
    expect(isToolValueOption({ icon: "box" })).toBe(false);
  });
});
