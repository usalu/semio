import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { BlockPalette } from "../../🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";
import { blockListKeyIntentV1 } from "../../🧱️elements/🧩️BlockListHost/🧭️model/🟦️.ts";
import cases from "./documents.json";

afterEach(cleanup);

it.each(["en", "de"] as const)("folds only the addressed palette section and adds to the selected step (%s)", (language) => {
  const instance = createShellI18nInstance(language);
  const onAdd = vi.fn();
  const palette = cases.palette.map(entry => ({ ...entry, iconId: "plus" as const }));
  const mount = (targetStepId?: string) => <UiI18nProvider instance={instance}><BlockPalette palette={palette} targetStepId={targetStepId} onAdd={onAdd} /></UiI18nProvider>;
  const view = render(mount());
  try {
    const trigger = view.getByRole("button", { name: cases.fold });
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    expect(view.queryByRole("button", { name: "Short text" })).toBeNull();
    expect(view.getByRole("button", { name: cases.visible[0] }).getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(view.getByRole("button", { name: cases.visible[0] }));
    fireEvent.keyDown(view.getByRole("button", { name: cases.visible[0] }), { key: "Enter" });
    expect(onAdd).not.toHaveBeenCalled();
    view.rerender(mount(cases.add[0]));
    for (const name of cases.visible) expect(view.getByRole("button", { name }).getAttribute("aria-disabled")).toBeNull();
    fireEvent.click(view.getByRole("button", { name: cases.visible[0] }));
    expect(onAdd.mock.calls).toEqual([cases.add]);
    fireEvent.click(trigger);
    expect(view.getByRole("button", { name: "Short text" })).toBeTruthy();
    expect(onAdd).toHaveBeenCalledTimes(1);
  } finally {
    view.unmount();
    disposeShellI18nInstance(instance);
  }
});

it.each(cases.keys)("resolves a block key only while it belongs to the row ($key)", row => {
  expect(blockListKeyIntentV1(row) ?? null).toBe(row.intent);
});
