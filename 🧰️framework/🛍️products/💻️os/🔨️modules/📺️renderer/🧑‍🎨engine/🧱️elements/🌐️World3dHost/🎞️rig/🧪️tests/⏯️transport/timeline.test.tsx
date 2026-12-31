import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { afterEach, expect, it } from "vitest";
import { RigTransportBar } from "../../🎛️transport-bar/🟦️.tsx";
import { createRigTransportStore } from "../../⏯️transport/🟦️.ts";
import cases from "./timeline-end.json";
import frameCases from "./frame-step.json";
import clipLabels from "./clip-labels.json";
import type { RigClip } from "../../🧬️lane/🟦️.ts";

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

it.each(clipLabels.cases)("distinguishes animations and faults by label in $language", ({ language, trigger, fault }) => {
  const ui = createShellI18nInstance(language);
  const clips = clipLabels.clips as RigClip[];
  const store = createRigTransportStore();
  store.send({ type: "clips", clips });
  try {
    const view = render(<UiI18nProvider instance={ui}><RigTransportBar id="rig" store={store} clips={clips} cameras={[]} locale={language} /></UiI18nProvider>);
    const picker = view.getByRole("combobox", { name: trigger });
    expect(picker.textContent).toBe(clipLabels.labels[0]);
    expect(view.getByRole("status").textContent).toContain(`${clipLabels.labels[2]}: ${fault}`);
    fireEvent.keyDown(picker, { key: "ArrowDown" });
    for (const label of clipLabels.labels) expect(view.getByRole("option", { name: label }).textContent).toBe(label);
    expect(view.getByRole("option", { name: clipLabels.labels[2] }).getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(view.getByRole("option", { name: clipLabels.labels[1] }));
    expect(store.get().clip).toBe(clips[1].id);
    expect(store.get().duration).toBe(clips[1].duration);
    expect(picker.textContent).toBe(clipLabels.labels[1]);
  } finally { disposeShellI18nInstance(ui); }
});
