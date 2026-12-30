import userEvent from "@testing-library/user-event";
import Ajv from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import { keyboardBackTargetV1, keyboardStopOrderV1, keyboardSurfaceStepV1 } from "../🟦️.ts";
import table from "../🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import law from "./🧫️fixtures/🔣️.json";

const mount = (body: string) => {
  const { window } = new JSDOM(`<!doctype html><body>${body}</body>`);
  return { document: window.document, user: userEvent.setup({ document: window.document }), focused: () => (window.document.activeElement as HTMLElement | null)?.dataset.stop };
};

describe("keyboard areas", () => {
  it("keeps the table inside its schema", () => {
    const { $schema, ...rest } = table;
    expect(new Ajv({ strict: false }).validate(schema, rest)).toBe(true);
    expect($schema).toBe("./🧬️schema/🔣️.json");
  });

  it("orders the shell as the fixture says", () => {
    const { shell } = law;
    expect(keyboardStopOrderV1({ ...shell, hasTabStops: (surface) => shell.tabStops.includes(surface) })).toEqual(shell.order);
  });

  it("walks that order as user-event walks the same DOM, both ways", async () => {
    const order: readonly string[] = law.shell.order;
    const page = mount(order.map((stop) => (stop.startsWith("window:") ? `<div role="tabpanel" tabindex="0" data-stop="${stop}"></div>` : `<button data-stop="${stop}">${stop}</button>`)).join(""));
    for (const stop of order) {
      await page.user.tab();
      expect(page.focused()).toBe(stop);
    }
    for (const stop of [...order].reverse().slice(1)) {
      await page.user.tab({ shift: true });
      expect(page.focused()).toBe(stop);
    }
  });

  it("steps back one level per Escape and never to nowhere", () => {
    const page = mount(`<div data-slot="panel"><button role="tab" aria-selected="true" data-stop="tab">t</button><div role="tree"><div data-slot="tree-section-wrapper"><div role="button" aria-expanded="true" tabindex="0" data-stop="section">s</div><div role="treeitem" tabindex="0" data-stop="row"><input data-stop="field"></div></div></div></div><div data-dock-window-host="" tabindex="0" data-stop="frame"><div role="application" tabindex="0" data-stop="canvas"></div></div>`);
    const stop = (name: string) => page.document.querySelector<HTMLElement>(`[data-stop="${name}"]`)!;
    let from = stop(law.back.start);
    for (const expected of law.back.steps) {
      const to = keyboardBackTargetV1(from, () => stop("canvas"));
      expect(to?.dataset.stop ?? null).toBe(expected);
      if (to) from = to;
    }
  });

  it("leaves a surface exactly where user-event moves past its controls", async () => {
    const { stops, steps } = law.surface;
    const inner = Array.from({ length: stops }, (_, index) => `<button data-stop="${index}">${index}</button>`).join("");
    const page = mount(`<button data-stop="before">before</button>${inner}<button data-stop="after">after</button>`);
    const button = (name: string) => page.document.querySelector<HTMLElement>(`[data-stop="${name}"]`)!;
    let focus: number | null = null;
    for (const step of steps) {
      const key = step.key as "tab" | "shift+tab" | "escape";
      if (key !== "escape") {
        if (focus === null) button(key === "tab" ? "before" : "after").focus();
        await page.user.tab({ shift: key === "shift+tab" });
        const landed = page.focused();
        expect(landed === "before" || landed === "after" ? null : Number(landed), JSON.stringify(step)).toBe(step.focus);
      }
      focus = keyboardSurfaceStepV1(stops, focus, key);
      expect(focus, JSON.stringify(step)).toBe(step.focus);
    }
  });
});
