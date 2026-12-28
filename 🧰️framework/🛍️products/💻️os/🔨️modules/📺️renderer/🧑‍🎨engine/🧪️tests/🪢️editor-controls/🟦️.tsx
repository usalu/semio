// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { uiI18n } from "@semio-tech/ui-react";
import { afterEach, expect, it, vi } from "vitest";
import { OpenWithPrompt, OpenWithPromptHostV1 } from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";
import cases from "./controls.json";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it("groups the app choices in adjoining full-width rows with native radio selection", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const host = new OpenWithPromptHostV1();
  const controller = new AbortController();
  const pending = host.request({ name: "test", options: cases.apps, signal: controller.signal });
  const view = render(<OpenWithPrompt host={host} locale="en" />);
  const group = view.getByRole("radiogroup");
  expect(group.hasAttribute("data-shared-border-cells")).toBe(true);
  for (const app of cases.apps) {
    const radio = view.getByRole("radio", { name: app.label }) as HTMLInputElement;
    expect(radio.closest("label")?.hasAttribute("data-shared-border-cell")).toBe(true);
    fireEvent.click(radio);
    expect(radio.checked).toBe(true);
  }
  act(() => controller.abort());
  expect(await pending).toBeNull();
});
