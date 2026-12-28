import { expect, it } from "vitest";
import { createElement } from "react";
import { act, render } from "@semio-tech/ui-react/test";
import { InteractionSelectionContextV1, useInteractionSelectionV1, type InteractionSelectionPortV1 } from "./🟦️.ts";

it("subscribes on attachment, follows selection changes and retires the previous source", () => {
  const listeners = new Set<() => void>();
  let ids = ["a"];
  const port: InteractionSelectionPortV1 = {
    subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
    selection: () => ids,
  };
  function Tree() { return createElement("output", null, useInteractionSelectionV1("elements")?.join(",") ?? "none"); }
  const mount = (value: InteractionSelectionPortV1) => createElement(InteractionSelectionContextV1.Provider, { value }, createElement(Tree));
  const idle = { subscribe: () => () => {}, selection: () => null };
  const view = render(mount(idle));
  try {
    expect(view.container.textContent).toBe("none");
    view.rerender(mount(port));
    expect(view.container.textContent).toBe("a");
    act(() => { ids = ["b"]; listeners.forEach(listener => listener()); });
    expect(view.container.textContent).toBe("b");
    view.rerender(mount(idle));
    expect(view.container.textContent).toBe("none");
    expect(listeners.size).toBe(0);
  } finally { view.unmount(); }
});
