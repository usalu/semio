import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { DocumentCloseDialog } from "../../../../../🏛️ShellHost/🚪️close-guard/🟦️.tsx";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { SupersedeDialogV1 } from "../../🟦️.tsx";
import { librarySupersedeTargetV1, SupersedeGateV1 } from "../../🟦️.ts";
import libraryCases from "./🔣️.json";

afterEach(cleanup);

it.each(libraryCases)("reports a failed library retry and requires a file before discard • $locale", async row => {
  const gate = new SupersedeGateV1();
  const store = vi.fn(async () => {});
  const saveFile = vi.fn(async () => true);
  gate.naming("Study");
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => false, store, wait: async () => {}, saveFile }) });
  const view = render(<SupersedeDialogV1 gate={gate} locale={row.locale} />);
  let result!: Promise<boolean>;
  await act(async () => { result = gate.allow(); });
  let dialog = await view.findByRole("alertdialog", { name: row.title });
  expect(within(dialog).queryByRole("alert")).toBeNull();
  expect(within(dialog).queryByRole("button", { name: row.discard })).toBeNull();
  await act(async () => { fireEvent.click(within(dialog).getByRole("button", { name: row.retry })); });
  dialog = await view.findByRole("alertdialog", { name: row.title });
  expect(within(dialog).getByRole("alert").textContent).toBe(row.failure);
  expect(within(dialog).queryByRole("button", { name: row.discard })).toBeNull();
  expect(store).toHaveBeenCalledTimes(2);
  await act(async () => { fireEvent.click(within(dialog).getByRole("button", { name: row.saveFile })); });
  expect(saveFile).toHaveBeenCalledTimes(1);
  expect(within(dialog).getByRole("button", { name: row.discard })).toBeTruthy();
  await act(async () => { fireEvent.click(within(dialog).getByRole("button", { name: row.stay })); });
  expect(await result).toBe(false);
});

it("preserves generic supersede failure feedback", async () => {
  const gate = new SupersedeGateV1();
  gate.connect({ capture: () => ({ name: "Study", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "too-large" as const }) });
  const view = render(<SupersedeDialogV1 gate={gate} locale="en" />);
  let result!: Promise<boolean>;
  await act(async () => { result = gate.allow(); });
  await act(async () => { fireEvent.click(view.getByRole("button", { name: "Save and continue" })); });
  expect(view.getByRole("alert").textContent).toBe("This document is too large to be saved as a file that can be opened again.");
  await act(async () => { fireEvent.click(view.getByRole("button", { name: "Cancel" })); });
  expect(await result).toBe(false);
});

it.each(libraryCases)("shows cancellable progress while a library retry waits • $locale", async row => {
  const gate = new SupersedeGateV1();
  let release!: () => void;
  const blocked = new Promise<void>(resolve => { release = resolve; });
  let waits = 0;
  let stored = false;
  const store = vi.fn(async () => {});
  gate.naming("Study");
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => stored, store, wait: async () => { if (++waits > 100) await blocked; }, saveFile: async () => true }) });
  const view = render(<SupersedeDialogV1 gate={gate} locale={row.locale} />);
  let result!: Promise<boolean>;
  await act(async () => { result = gate.allow(); });
  const dialog = await view.findByRole("alertdialog", { name: row.title });
  const retry = within(dialog).getByRole("button", { name: row.retry });
  retry.focus();
  await act(async () => { fireEvent.click(retry); });
  expect(within(dialog).getByText(row.saving).getAttribute("aria-busy")).toBe("true");
  expect(within(dialog).queryByRole("button", { name: row.retry })).toBeNull();
  expect(await gate.allow()).toBe(false);
  const cancel = within(dialog).getByRole("button", { name: row.cancel });
  expect(dialog.ownerDocument.activeElement).toBe(cancel);
  await act(async () => { fireEvent.keyDown(cancel, { key: "Escape" }); });
  expect(await result).toBe(false);
  stored = true;
  await act(async () => { release(); });
  expect(view.queryByRole("alertdialog")).toBeNull();
});


it("contains keyboard focus in the owning shell and restores it on cancellation", async () => {
  const root = document.createElement("div");
  const app = document.createElement("div");
  const portal = document.createElement("div");
  root.append(app, portal);
  document.body.append(root);
  const scope = createShellScope({ storage: { get: () => null, set: () => {}, remove: () => {} }, initialLocale: "en" });
  scope.rootRef.current = root;
  scope.portalLayerRef.current = portal;
  const gate = new SupersedeGateV1();
  gate.naming("Study");
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => false, store: async () => {}, wait: async () => {}, saveFile: async () => true }) });
  const view = render(<ShellScopeProvider scope={scope}><button type="button">Underlying action</button><SupersedeDialogV1 gate={gate} locale="en" /></ShellScopeProvider>, { container: app, baseElement: root });
  try {
    const underlying = view.getByRole("button", { name: "Underlying action" });
    underlying.focus();
    let result!: Promise<boolean>;
    await act(async () => { result = gate.allow(); });
    const dialog = await view.findByRole("alertdialog", { name: "Unsaved changes" });
    const stay = within(dialog).getByRole("button", { name: "Stay here" });
    const last = within(dialog).getByRole("button", { name: "Save as file" });
    expect(portal.contains(dialog)).toBe(true);
    expect(app.hasAttribute("inert")).toBe(true);
    expect(app.getAttribute("aria-hidden")).toBe("true");
    expect(document.activeElement).toBe(stay);
    underlying.focus();
    expect(document.activeElement).toBe(stay);
    fireEvent.keyDown(stay, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(last);
    fireEvent.keyDown(last, { key: "Tab" });
    expect(document.activeElement).toBe(stay);
    await act(async () => { fireEvent.keyDown(stay, { key: "Escape" }); });
    expect(await result).toBe(false);
    expect(document.activeElement).toBe(underlying);
    expect(app.hasAttribute("inert")).toBe(false);
    expect(app.hasAttribute("aria-hidden")).toBe(false);
  } finally {
    view.unmount();
    root.remove();
  }
});


it("preserves direct close guard actions and backup gating", async () => {
  const keep = vi.fn();
  const retry = vi.fn();
  const discard = vi.fn();
  const user = userEvent.setup();
  const view = render(<DocumentCloseDialog name="House" locale="en" failure={null} onKeep={keep} onRetry={retry} onSaveFile={async () => true} onDiscard={discard} />);
  expect(view.queryByRole("button", { name: "Discard and continue" })).toBeNull();
  await user.keyboard("{Escape}");
  expect(keep).toHaveBeenCalledTimes(1);
  await user.click(view.getByRole("button", { name: "Try again" }));
  expect(retry).toHaveBeenCalledTimes(1);
  await user.click(view.getByRole("button", { name: "Save as file" }));
  await user.click(await view.findByRole("button", { name: "Discard and continue" }));
  expect(discard).toHaveBeenCalledTimes(1);
});

it("cancels the supersede file export when staying", async () => {
  const gate = new SupersedeGateV1();
  let signal: AbortSignal | undefined, finish!: (saved: boolean) => void;
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => false, store: async () => {}, wait: async () => {}, saveFile: (value: AbortSignal) => { signal = value; return new Promise<boolean>(resolve => { finish = resolve; }); } }) });
  const view = render(<SupersedeDialogV1 gate={gate} locale="en" />);
  let allowed!: Promise<boolean>;
  await act(async () => { allowed = gate.allow(); });
  fireEvent.click(view.getByRole("button", { name: "Save as file" }));
  fireEvent.click(view.getByRole("button", { name: "Stay here" }));
  expect(signal?.aborted).toBe(true);
  await act(async () => { finish(true); });
  expect(await allowed).toBe(false);
  expect(view.queryByRole("alertdialog")).toBeNull();
});
