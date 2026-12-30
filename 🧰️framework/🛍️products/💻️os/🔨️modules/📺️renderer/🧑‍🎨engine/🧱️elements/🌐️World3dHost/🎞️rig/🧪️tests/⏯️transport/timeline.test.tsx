import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { afterEach, expect, it } from "vitest";
import { RigTransportBar } from "../../🎛️transport-bar/🟦️.tsx";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import cases from "./timeline-end.json";
import frameCases from "./frame-step.json";

afterEach(cleanup);

it.each(cases)("timeline $name reaches the final sample", ({ duration, initial, key, expected }) => {
  const locale = createShellI18nInstance("en");
  const clip = { id: "one", name: "One", duration, channels: [], disabled: null };
  const store = createRigTransportStore(); store.send({ type: "clips", clips: [clip] });
  if (initial !== undefined) store.send({ type: "seek", time: initial });
  try {
    const view = render(<UiI18nProvider instance={locale}><RigTransportBar id="rig" store={store} clips={[clip]} cameras={[]} locale="en" /></UiI18nProvider>);
    const slider = view.getByRole("slider", { name: "Time" }); slider.focus();
    act(() => { fireEvent.keyDown(slider, { key }); fireEvent.keyUp(slider, { key }); });
    expect(store.get().time).toBeCloseTo(expected, 10);
    expect(Number(slider.getAttribute("aria-valuenow"))).toBeCloseTo(expected, 10);
    expect(document.activeElement).toBe(slider);
  } finally { disposeShellI18nInstance(locale); }
});


it.each(frameCases)("$name", ({ duration, start, button, expected }) => {
  const locale = createShellI18nInstance("en");
  const clip = { id: "one", name: "One", duration, channels: [], disabled: null };
  const store = createRigTransportStore(); store.send({ type: "clips", clips: [clip] }); store.send({ type: "seek", time: start });
  try {
    const view = render(<UiI18nProvider instance={locale}><RigTransportBar id="rig" store={store} clips={[clip]} cameras={[]} locale="en" /></UiI18nProvider>);
    const control = view.getByRole("button", { name: button }); control.focus();
    act(() => { fireEvent.click(control); });
    expect(store.get().time).toBeCloseTo(expected, 10);
    expect(document.activeElement).toBe(control);
  } finally { disposeShellI18nInstance(locale); }
});
