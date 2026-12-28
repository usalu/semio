import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { renderToStaticMarkup } from "react-dom/server";
import { SurfaceControlStack } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/stack.json";

for (const state of fixture.states) {
  test(`surface overlays reserve room for ${state.toolbarChildren} toolbar`, () => {
    const markup = renderToStaticMarkup(
      <SurfaceControlStack toolbar={state.toolbar ? <button>Play</button> : null}>
        <button>Settings</button>
      </SurfaceControlStack>,
    );
    const dom = new JSDOM(markup);
    try {
      const body = dom.window.document.body;
      const stack = body.querySelector<HTMLElement>("[data-slot=surface-control-stack]");
      expect(body.querySelectorAll("button")).toHaveLength(1 + state.toolbarChildren);
      if (state.toolbar) {
        expect(stack?.style.gridTemplateRows).toBe(fixture.stackRows);
        expect(Array.from(stack!.children, (child) => child.textContent)).toEqual(["Settings", "Play"]);
      } else {
        expect(stack).toBeNull();
      }
    } finally {
      dom.window.close();
    }
  });
}
