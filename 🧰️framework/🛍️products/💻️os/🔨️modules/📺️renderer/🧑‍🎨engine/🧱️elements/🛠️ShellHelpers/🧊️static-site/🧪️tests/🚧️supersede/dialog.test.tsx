import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { SupersedeDialogV1 } from "../../🚧️supersede/🟦️.tsx";
import { SUPERSEDE_LABELS_V1 as labels, SupersedeGateV1, type SupersedeSaveV1 } from "../../🚧️supersede/🟦️.ts";
import cases from "./dialog.json";

afterEach(cleanup);

it.each(cases)("protects the original document on $choice ($save) • $locale", async row => {
  const locale = row.locale as "en" | "de";
  const gate = new SupersedeGateV1();
  const save = vi.fn(async () => row.save as SupersedeSaveV1);
  gate.connect({ capture: () => ({ name: "Study", alive: () => true, current: () => true, atRisk: async () => true, save }) });
  const view = render(<SupersedeDialogV1 gate={gate} locale={locale} />);
  let result!: Promise<boolean>;
  await act(async () => { result = gate.allow(); });
  const dialog = await view.findByRole("alertdialog", { name: labels.title[locale] });
  expect(dialog.textContent).toContain("Study");
  const button = (choice: "cancel" | "save" | "discard") => view.getByRole("button", { name: labels[choice][locale] });
  expect(document.activeElement).toBe(button("cancel"));
  expect(button("cancel").closest("[data-shared-border-scroll]")).toBeTruthy();
  await act(async () => {
    if (row.choice === "escape") fireEvent.keyDown(button("cancel"), { key: "Escape", code: "Escape" });
    else fireEvent.click(button(row.choice as "cancel" | "save" | "discard"));
  });
  if (row.save !== "saved") {
    expect(document.activeElement).toBe(button("cancel"));
    expect((await view.findByRole("alert")).textContent).toBe(labels[row.save === "failed" ? "failed" : "tooLarge"][locale]);
    await act(async () => { fireEvent.click(button("cancel")); });
  }
  expect(await result).toBe(row.allowed);
  expect(save).toHaveBeenCalledTimes(Number(row.choice === "save"));
  expect(gate.current()).toBeNull();
});
