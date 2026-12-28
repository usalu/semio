import viewport from "./viewport.json";
import { useRef } from "react";
import { BlockPalette } from "../../🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";
import { createInputBarrierV1 } from "../../🧱️elements/🚦️input-order/🟦️.ts";
import { useShellHeldControlsV1 } from "../../🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DEFAULT_UI_DRIVER, UiDriverProvider, detectShellLocale, uiI18n } from "@semio-tech/ui-react";
import { isShellLocale } from "@semio-tech/framework";
import { BlockListHost } from "../../🧱️elements/🧩️BlockListHost/🟦️.tsx";
import { blockListPresentationFixture as fixture } from "@semio-tech/ui/testing/fixtures";

afterEach(() => cleanup());

describe("BlockList presentation parity", () => {
  it("draws steps, blocks and the palette as shared-border rows without a native border or gap", () => {
    const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette: fixture.palette } };
    const view = render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={vi.fn()} /></UiDriverProvider>);
    const steps = view.container.querySelectorAll<HTMLElement>(".semio-step-card");
    expect(steps.length).toBeGreaterThan(0);
    for (const step of steps) {
      expect(step.getAttribute("data-slot")).toBe("shared-border-row");
      expect(step.getAttribute("data-orientation")).toBe("vertical");
      expect(step.hasAttribute("data-shared-border-frame")).toBe(false);
      expect(step.parentElement?.hasAttribute("data-shared-border-cell")).toBe(true);
    }
    for (const block of view.container.querySelectorAll<HTMLElement>(".semio-block-card")) {
      expect(block.hasAttribute("data-shared-border-frame")).toBe(false);
      expect(block.parentElement?.hasAttribute("data-shared-border-cell")).toBe(true);
    }
    const palette = view.container.querySelector(".semio-palette") as HTMLElement;
    expect(palette.getAttribute("data-slot")).toBe("shared-border-row");
    expect(view.container.querySelector(".semio-block-list-host")?.hasAttribute("data-shared-border-frame")).toBe(true);
    expect(view.container.querySelector(".semio-step-card, .semio-block-card, .semio-palette > div")?.className).not.toMatch(/\brounded\b|\bborder\b/);
    view.unmount();
  });

  it("selects authored page and question targets through accessible controls", () => {
    for (const selection of fixture.selectionCases) {
      const onAction = vi.fn();
      const node = {
        surfaceId: "form-design",
        controllerId: "forms",
        blockList: { steps: fixture.steps, palette: [], domainId: "fields", selectedId: "load" },
      };
      const view = render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={onAction} /></UiDriverProvider>);
      const button = screen.getByRole("button", { name: selection.label });
      expect(button.getAttribute("aria-pressed")).toBe(selection.target.id === "load" ? "true" : "false");
      fireEvent.click(button);
      expect(onAction).toHaveBeenCalledTimes(1);
      expect(onAction).toHaveBeenCalledWith({
        controllerId: "forms",
        action: "interactionSelect",
        args: { domainId: "fields", targets: JSON.stringify([selection.target]), merge: "replace", method: "pick" },
      });
      view.unmount();
    }
  });

  it("renders only the shared localized chrome and exposes palette keyboard activation", async () => {
    const previousLocale = detectShellLocale(uiI18n.resolvedLanguage || uiI18n.language) ?? "en";
    try {
      for (const locale of fixture.locales) {
        if (!isShellLocale(locale.locale)) throw new Error(`block-list fixture names an unsupported locale ${locale.locale}`);
        await uiI18n.changeLanguage(locale.locale);
        const onAction = vi.fn();
        const node = {
          surfaceId: `block-list-${locale.locale}`,
          controllerId: "controller.block-list",
          blockList: { steps: fixture.steps, palette: fixture.palette },
        };
        const view = render(
          <UiDriverProvider driver={DEFAULT_UI_DRIVER}>
            <BlockListHost node={node as never} onAction={onAction} />
          </UiDriverProvider>,
        );
        expect(view.container.textContent).toContain(locale.steps);
        expect(screen.getByRole("button", { name: locale.addStep })).toBeTruthy();
        const palette = screen.getByRole("button", { name: fixture.palette[0].label });
        expect(palette.getAttribute("data-block-kind")).toBe(fixture.palette[0].blockKind);
        expect(view.container.querySelector(".semio-palette")?.firstElementChild?.contains(palette)).toBe(true);
        for (const absent of fixture.absentVisualText) expect(view.container.textContent).not.toContain(absent);

        for (const shortcut of viewport.shortcuts) {
          expect.soft(fireEvent.keyDown(palette, shortcut)).toBe(true);
          fireEvent.click(palette, { ...shortcut, detail: 0 });
        }
        expect(onAction).not.toHaveBeenCalled();
        fireEvent.keyDown(palette, { key: "Enter" });
        fireEvent.keyDown(palette, { key: " " });
        expect(onAction).toHaveBeenNthCalledWith(1, { controllerId: node.controllerId, action: "addBlock", args: fixture.actions[1].args });
        expect(onAction).toHaveBeenNthCalledWith(2, { controllerId: node.controllerId, action: "addBlock", args: fixture.actions[1].args });
        fireEvent.click(palette);
        expect(onAction).toHaveBeenNthCalledWith(3, { controllerId: node.controllerId, action: "addBlock", args: fixture.actions[1].args });
        const setData = vi.fn();
        fireEvent.dragStart(palette.parentElement!, { dataTransfer: { setData, effectAllowed: "none" } });
        expect(setData).toHaveBeenCalledWith("application/x-semio-block-list-block-kind", fixture.palette[0].blockKind);
        fireEvent.click(screen.getByRole("button", { name: locale.addStep }));
        expect(onAction).toHaveBeenNthCalledWith(4, { controllerId: node.controllerId, action: "addStep", args: fixture.actions[0].args });
        for (const deletion of fixture.deletionCases) {
          fireEvent.click(screen.getByRole("button", { name: deletion.labels[locale.locale] }));
          expect(onAction).toHaveBeenLastCalledWith({ controllerId: node.controllerId, action: deletion.action, args: deletion.args });
        }
        view.unmount();
      }
    } finally {
      await uiI18n.changeLanguage(previousLocale);
    }
  });

  it("targets the selected step, selected block parent, or first current step and disables an empty palette", () => {
    for (const targetCase of fixture.targetCases) {
      const onAction = vi.fn();
      const steps = targetCase.steps === "empty" ? [] : fixture.steps;
      const node = {
        surfaceId: `block-list-${targetCase.name}`,
        controllerId: "controller.block-list",
        blockList: {
          steps: steps,
          palette: fixture.palette,
          ...(targetCase.selectedId ? { selectedId: targetCase.selectedId } : {}),
        },
      };
      const view = render(
        <UiDriverProvider driver={DEFAULT_UI_DRIVER}>
          <BlockListHost node={node as never} onAction={onAction} />
        </UiDriverProvider>,
      );
      const palette = screen.getByRole("button", { name: fixture.palette[0].label });
      if (targetCase.expectedStepId) {
        expect(palette.getAttribute("aria-disabled")).toBeNull();
        expect(palette.tabIndex).toBe(0);
        fireEvent.click(palette);
        expect(onAction).toHaveBeenCalledWith({
          controllerId: node.controllerId,
          action: "addBlock",
          args: { stepId: targetCase.expectedStepId, kind: fixture.palette[0].blockKind },
        });
      } else {
        expect(palette.getAttribute("aria-disabled")).toBe("true");
        expect(palette.tabIndex).toBe(-1);
        fireEvent.click(palette);
        fireEvent.keyDown(palette, { key: "Enter" });
        expect(palette.parentElement?.getAttribute("draggable")).toBe("false");
        const setData = vi.fn();
        fireEvent.dragStart(palette.parentElement!, { dataTransfer: { setData, effectAllowed: "none" } });
        expect(setData).not.toHaveBeenCalled();
        expect(onAction).not.toHaveBeenCalled();
      }
      view.unmount();
    }
  });

  it("renames step and block titles inline only when the scene maps renaming", () => {
    for (const locale of fixture.locales) expect(fixture.renameLabels[locale.locale as "en" | "de"]).toBeTruthy();
    for (const domainId of ["fields", undefined]) {
      for (const renameCase of fixture.renameCases) {
        const onAction = vi.fn();
        const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette: [], commands: ["renameBlock", "renameStep"], ...(domainId ? { domainId } : {}) } };
        const view = render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={onAction} /></UiDriverProvider>);
        const title = screen.getByRole("button", { name: renameCase.title });
        title.focus();
        if (renameCase.open === "f2") fireEvent.keyDown(title, { key: "F2" });
        else fireEvent.doubleClick(title);
        const input = screen.getByRole("textbox", { name: `${fixture.renameLabels.en}: ${renameCase.title}` }) as HTMLInputElement;
        expect(input.value).toBe(renameCase.title);
        expect(document.activeElement).toBe(input);
        fireEvent.change(input, { target: { value: renameCase.text } });
        if (renameCase.finish === "blur") fireEvent.blur(input);
        else fireEvent.keyDown(input, { key: renameCase.finish === "enter" ? "Enter" : "Escape" });
        expect(screen.queryByRole("textbox")).toBeNull();
        if (renameCase.finish !== "blur") expect(document.activeElement).toBe(screen.getByRole("button", { name: renameCase.title }));
        expect(onAction).toHaveBeenCalledTimes(renameCase.action ? 1 : 0);
        if (renameCase.action) expect(onAction).toHaveBeenCalledWith({ controllerId: "forms", action: renameCase.action, args: renameCase.args });
        view.unmount();
      }
    }
    const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette: [], domainId: "fields" } };
    render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={vi.fn()} /></UiDriverProvider>);
    const title = screen.getByRole("button", { name: "Basics" });
    fireEvent.keyDown(title, { key: "F2" });
    fireEvent.doubleClick(title);
    expect(screen.queryByRole("textbox")).toBeNull();
  });

  it("merges title clicks by modifier and presses every selected row", () => {
    const { selectedId, selectedIds, pressed } = fixture.multiSelection;
    const onAction = vi.fn();
    const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette: [], domainId: "fields", selectedId, selectedIds } };
    render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={onAction} /></UiDriverProvider>);
    for (const [name, value] of Object.entries(pressed)) expect(screen.getByRole("button", { name }).getAttribute("aria-pressed")).toBe(value);
    for (const mergeCase of fixture.mergeCases) {
      fireEvent.click(screen.getByRole("button", { name: fixture.selectionCases[0].label }), mergeCase.modifiers);
      expect(onAction).toHaveBeenLastCalledWith({ controllerId: "forms", action: "interactionSelect", args: { domainId: "fields", targets: JSON.stringify([fixture.selectionCases[0].target]), merge: mergeCase.merge, method: "pick" } });
    }
  });

  it("explains empty step and block lists in the shell language", async () => {
    const previousLocale = detectShellLocale(uiI18n.resolvedLanguage || uiI18n.language) ?? "en";
    try {
      for (const empty of fixture.emptyStates) {
        if (!isShellLocale(empty.locale)) throw new Error(`block-list fixture names an unsupported locale ${empty.locale}`);
        await uiI18n.changeLanguage(empty.locale);
        for (const [steps, present, absent] of [[[], empty.steps, empty.blocks], [fixture.steps, empty.blocks, empty.steps]] as const) {
          const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps, palette: [] } };
          const view = render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={vi.fn()} /></UiDriverProvider>);
          expect(view.container.textContent).toContain(present);
          expect(view.container.textContent).not.toContain(absent);
          view.unmount();
        }
      }
    } finally {
      await uiI18n.changeLanguage(previousLocale);
    }
  });

  it.each(viewport.delivery)("keeps $input on the selected step from $start through $end", async ({ input, start, end, delivered }) => {
    const barrier = createInputBarrierV1();
    const add = vi.fn();
    const notice = vi.fn();
    function Palette({ step }: { step: string }) {
      const root = useRef<HTMLDivElement>(null);
      useShellHeldControlsV1(root, "en", notice, barrier);
      return <div ref={root}><BlockPalette palette={fixture.palette} targetStepId={step} onAdd={add} /></div>;
    }
    const view = render(<Palette step={start} />);
    let settle!: () => void;
    const pending = new Promise<{ kind: "applied" }>(resolve => { settle = () => resolve({ kind: "applied" }); });
    barrier.track("startTool", "user", pending);
    const choice = screen.getByRole("button", { name: fixture.palette[0].label });
    if (input === "click") fireEvent.click(choice);
    else fireEvent.keyDown(choice, { key: input });
    expect(add).not.toHaveBeenCalled();
    view.rerender(<Palette step={end} />);
    await act(async () => { settle(); await pending; });
    await waitFor(() => expect(add.mock.calls.length + notice.mock.calls.length).toBe(1));
    expect(add.mock.calls).toEqual(delivered ? [[start, fixture.palette[0].blockKind]] : []);
  });

  it("groups consecutive palette entries under one accessible heading", () => {
    const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette: fixture.groupedPalette.entries } };
    render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={vi.fn()} /></UiDriverProvider>);
    expect(screen.getAllByRole("group")).toHaveLength(fixture.groupedPalette.groups.length);
    for (const group of fixture.groupedPalette.groups) {
      expect(screen.getAllByRole("heading", { name: group.heading })).toHaveLength(1);
      const owned = [...screen.getByRole("group", { name: group.heading }).querySelectorAll('[role="button"][data-block-kind]')];
      expect(owned.map((button) => button.getAttribute("aria-label"))).toEqual(group.labels);
      const trigger = screen.getByRole("button", { name: group.heading });
      fireEvent.click(trigger);
      expect(trigger.getAttribute("aria-expanded")).toBe("false");
      expect(owned.every(button => button.closest("[hidden]") || !button.isConnected)).toBe(true);
      fireEvent.click(trigger);
      expect(trigger.getAttribute("aria-expanded")).toBe("true");
    }
  });
});
