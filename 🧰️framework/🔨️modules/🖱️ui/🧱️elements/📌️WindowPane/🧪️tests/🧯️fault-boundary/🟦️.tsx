import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { PaneFaultBoundary } from "../../🧯️fault-boundary/🟦️.tsx";

it("keeps a render error inside its pane and draws the part again on retry", async () => {
  const quiet = vi.spyOn(console, "error").mockImplementation(() => {});
  let broken = true;
  const Part = () => {
    if (broken) throw new Error("boom");
    return createElement("p", null, "drawn");
  };
  const container = document.body.appendChild(document.createElement("div"));
  await act(async () => createRoot(container).render(createElement("div", null, createElement("p", null, "neighbour"), createElement(PaneFaultBoundary, null, createElement(Part)))));
  expect(container.textContent).toContain("neighbour");
  expect(container.querySelector('[role="alert"]')!.textContent).toContain("boom");
  broken = false;
  await act(async () => container.querySelector("button")!.click());
  expect(container.textContent).toContain("drawn");
  expect(container.querySelector('[role="alert"]')).toBeNull();
  quiet.mockRestore();
});
