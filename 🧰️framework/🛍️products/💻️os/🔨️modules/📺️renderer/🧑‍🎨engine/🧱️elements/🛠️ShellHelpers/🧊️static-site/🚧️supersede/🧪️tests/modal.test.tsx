import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { SupersedeGateV1, type SupersedeSaveV1, type SupersedeTargetV1 } from "../🟦️.ts";
import { SupersedeDialogV1 } from "../🟦️.tsx";
import fixture from "./modal.json" with { type: "json" };

afterEach(cleanup);

const target = (name: string | null, save: (signal?: AbortSignal) => Promise<SupersedeSaveV1>): SupersedeTargetV1 => ({
  name, save, alive: () => true, current: () => true, atRisk: async () => true,
});

it.each(fixture)("$locale answers the at-risk request with $choice", async row => {
  const gate = new SupersedeGateV1();
  const save = vi.fn(async () => "saved" as const);
  gate.connect({ capture: () => target("Fixture drawing", save) });
  render(<><button>File</button><SupersedeDialogV1 gate={gate} locale={row.locale} /></>);
  const source = screen.getByRole("button", { name: "File" });
  source.focus();
  const request = gate.allow();
  const dialog = await screen.findByRole("alertdialog", { name: row.title });
  expect(dialog.textContent).toContain("Fixture drawing");
  const defaultAction = screen.getByRole("button", { name: row.locale === "de" ? "Abbrechen" : "Cancel" });
  await waitFor(() => expect(document.activeElement).toBe(defaultAction));
  fireEvent.click(screen.getByRole("button", { name: row.action }));
  expect(await request).toBe(row.allowed);
  expect(save).toHaveBeenCalledTimes(row.choice === "save" ? 1 : 0);
  await waitFor(() => expect(document.activeElement).toBe(source));
});

it("Escape cancels the offered replacement", async () => {
  const gate = new SupersedeGateV1();
  gate.connect({ capture: () => target(null, async () => "failed") });
  render(<SupersedeDialogV1 gate={gate} locale="en" />);
  const request = gate.allow();
  const dialog = await screen.findByRole("alertdialog");
  fireEvent.keyDown(dialog, { key: "Escape" });
  expect(await request).toBe(false);
});

it.each([false, true])("removing the shell cancels a risk check settled before teardown: %s", async settled => {
  const gate = new SupersedeGateV1();
  let resolveDocument = (_value: { name: string | null }) => {};
  gate.connect({
    capture: async () => {
      const loaded = await new Promise<{ name: string | null }>(resolve => { resolveDocument = resolve; });
      return target(loaded.name, async () => "failed");
    },
  });
  const shell = render(<SupersedeDialogV1 gate={gate} locale="en" />);
  const result = vi.fn();
  void gate.allow().then(result);
  if (settled) resolveDocument({ name: "Late result" });
  shell.unmount();
  if (!settled) resolveDocument({ name: "Late result" });
  await waitFor(() => expect(result).toHaveBeenCalledWith(false));
  expect(gate.current()).toBe(null);
});

it("removing the shell before the accepted save starts cancels the replacement", async () => {
  const gate = new SupersedeGateV1();
  const save = vi.fn(async () => "saved" as const);
  gate.connect({ capture: () => target("Fixture drawing", save) });
  const shell = render(<SupersedeDialogV1 gate={gate} locale="en" />);
  const request = gate.allow();
  await screen.findByRole("alertdialog");
  gate.current()!.answer("save");
  shell.unmount();
  expect(await request).toBe(false);
  expect(save).not.toHaveBeenCalled();
});

it("passes cancellation to the in-flight Save while refusing the replacement", async () => {
  const gate = new SupersedeGateV1(), request = new AbortController();
  let started: AbortSignal | undefined;
  let finish = () => {};
  const wait = new Promise<void>(resolve => { finish = resolve; });
  const save = vi.fn(async (signal?: AbortSignal) => { started = signal; await wait; return "saved" as const; });
  gate.connect({ capture: () => target("Open document", save) });
  render(<SupersedeDialogV1 gate={gate} locale="en" />);
  const result = gate.allow(request.signal);
  fireEvent.click(await screen.findByRole("button", { name: "Save and continue" }));
  try {
    await waitFor(() => expect(save).toHaveBeenCalledOnce());
    request.abort();
    expect(started?.aborted).toBe(true);
  } finally { finish(); }
  expect(await result).toBe(false);
});
