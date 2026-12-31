/** 🙋️ The question File ▸ New asks before it replaces unsaved work: its words, its answers, Escape and where the focus goes back to. */
import "../../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts";
import { act, cleanup, render, waitFor, within } from "@testing-library/react";
import { useState } from "react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Dialog, DialogContent, ESCAPE_RANK_PANEL_V1, registerEscapeSurfaceV1 } from "@semio-tech/ui-react";
import { SupersedeGateV1, supersededForNewDocumentV1 } from "../../🚧️supersede/🟦️.ts";
import { SupersedeDialogV1 } from "../../🚧️supersede/🟦️.tsx";
import law from "./🧫️fixtures/🔣️.json";

afterEach(cleanup);

describe("replacing unsaved work with a new document", () => {
  for (const row of law.cases)
    it(row.name, async () => {
      const gate = new SupersedeGateV1(), user = userEvent.setup();
      gate.connect({ capture: () => ({ name: "Plan", alive: () => true, current: () => true, atRisk: async () => row.atRisk, save: async () => "saved" }) });
      const view = render(
        <>
          <button type="button">New</button>
          <SupersedeDialogV1 gate={gate} locale={row.locale} />
        </>,
      );
      const opener = view.getByRole("button", { name: "New" });
      opener.focus();
      let shown = law.shown;
      const replaced = supersededForNewDocumentV1(gate, () => shown, law.shown);
      if (row.answer !== null) {
        const dialog = await view.findByRole("alertdialog", { name: row.title! });
        const description = dialog.getAttribute("aria-describedby");
        expect(description && document.getElementById(description)?.textContent).toBe(law.descriptions[row.locale as keyof typeof law.descriptions]);
        expect(dialog.contains(document.activeElement)).toBe(true);
        if (row.switched) shown += 1;
        if (row.answer === "Escape") await user.keyboard("{Escape}");
        else {
          const choices = law.choices[row.locale as keyof typeof law.choices];
          await user.click(within(dialog).getByRole("button", { name: choices[row.answer as keyof typeof choices], exact: true }));
        }
      }
      expect(await replaced).toBe(row.replaced);
      await waitFor(() => expect(view.queryByRole("alertdialog")).toBeNull());
      expect(document.activeElement).toBe(opener);
    });
  it("takes Escape before a lower-priority surface", async () => {
    const gate = new SupersedeGateV1(), user = userEvent.setup(), underlying = vi.fn(() => true);
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, underlying);
    try {
      gate.connect({ capture: () => ({ name: "Plan", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
      const view = render(<SupersedeDialogV1 gate={gate} locale="en" />);
      const replaced = supersededForNewDocumentV1(gate, () => law.shown, law.shown);
      await view.findByRole("alertdialog");
      await user.keyboard("{Escape}");
      expect(await replaced).toBe(false);
      expect(underlying).not.toHaveBeenCalled();
      await waitFor(() => expect(view.queryByRole("alertdialog")).toBeNull());
      await user.keyboard("{Escape}");
      expect(underlying).toHaveBeenCalledTimes(1);
    } finally { unregister(); }
  });
  it("closes only the topmost dialog for each Escape", async () => {
    const gate = new SupersedeGateV1(), user = userEvent.setup(), underlying = vi.fn(() => true);
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, underlying);
    let showTop: () => void = () => {};
    function Stack() {
      const [top, setTop] = useState(false);
      showTop = () => setTop(true);
      return <><button type="button">New</button><SupersedeDialogV1 gate={gate} locale="en" /><Dialog open={top} onOpenChange={setTop}><DialogContent aria-label="Top" showCloseButton={false}><button type="button">Top action</button></DialogContent></Dialog></>;
    }
    try {
      gate.connect({ capture: () => ({ name: "Plan", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
      const view = render(<Stack />), opener = view.getByRole("button", { name: "New" });
      opener.focus();
      const replaced = supersededForNewDocumentV1(gate, () => law.shown, law.shown);
      await view.findByRole("alertdialog");
      act(() => showTop());
      await view.findByRole("dialog", { name: "Top" });
      for (const step of law.modalStack) {
        await user.keyboard(`{${step.key}}`);
        await waitFor(() => {
          expect(view.queryByRole("dialog", { name: "Top" }) !== null).toBe(step.top);
          expect(view.queryByRole("alertdialog", { hidden: true }) !== null).toBe(step.supersede);
        });
      }
      expect(await replaced).toBe(false);
      expect(underlying).not.toHaveBeenCalled();
      await waitFor(() => expect(document.activeElement).toBe(opener));
    } finally { unregister(); }
  });
  it("keeps keyboard and programmatic focus in the question", async () => {
    const gate = new SupersedeGateV1(), user = userEvent.setup();
    gate.connect({ capture: () => ({ name: "Plan", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
    const view = render(<><button type="button">New</button><button type="button">Outside</button><SupersedeDialogV1 gate={gate} locale="en" /></>);
    const opener = view.getByRole("button", { name: "New" });
    const outside = view.getByRole("button", { name: "Outside" });
    opener.focus();
    const replaced = supersededForNewDocumentV1(gate, () => law.shown, law.shown);
    const dialog = await view.findByRole("alertdialog");
    const choice = (name: string) => within(dialog).getByRole("button", { name: law.choices.en[name as keyof typeof law.choices.en], exact: true });
    expect(document.activeElement).toBe(choice(law.initialFocus));
    expect(outside.closest("[inert]")).not.toBeNull();
    for (const step of law.focus) {
      if (step.action === "outsideFocus") outside.focus();
      else await user.tab({ shift: step.action === "shiftTab" });
      expect(document.activeElement).toBe(choice(step.choice));
      expect(gate.current()).not.toBeNull();
    }
    await user.keyboard("{Escape}");
    expect(await replaced).toBe(false);
    await waitFor(() => expect(document.activeElement).toBe(opener));
    expect(outside.closest("[inert]")).toBeNull();
  });

});
