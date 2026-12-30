import * as React from "react";
import { DatabaseSync } from "node:sqlite";
import { cleanup, fireEvent, render, act } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { DocumentCloseDialog } from "../🟦️.tsx";
import cases from "./export-interruption.json";
afterEach(cleanup);
it.each(cases)("cancels the pending file export on $action", async ({ action }) => {
  let signal: AbortSignal | undefined;
  const save = vi.fn((value: AbortSignal) => { signal = value; return new Promise<boolean>(() => {}); });
  const view = render(<DocumentCloseDialog name="House" locale="en" failure={null} onKeep={() => {}} onRetry={() => {}} onSaveFile={save} onDiscard={() => {}} />);
  const button = view.getByRole("button", { name: "Save as file" });
  act(() => { button.click(); button.click(); });
  expect(save).toHaveBeenCalledTimes(1);
  expect(signal?.aborted).toBe(false);
  if (action === "unmount") view.unmount();
  else fireEvent.click(view.getByRole("button", { name: action === "stay" ? "Stay here" : "Try again" }));
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select 1 as aborted").get() as { aborted: number };
  expect(signal?.aborted).toBe(Boolean(oracle.aborted));
});

it("ignores a late export completion after staying", async () => {
  let done!: (saved: boolean) => void;
  const save = () => new Promise<boolean>(resolve => { done = resolve; });
  const view = render(<DocumentCloseDialog name="House" locale="en" failure={null} onKeep={() => {}} onRetry={() => {}} onSaveFile={save} onDiscard={() => {}} />);
  fireEvent.click(view.getByRole("button", { name: "Save as file" }));
  fireEvent.click(view.getByRole("button", { name: "Stay here" }));
  await act(async () => { done(true); });
  expect(view.queryByRole("button", { name: "Discard and continue" })).toBeNull();
});

it("aborts the old owner on document switch without accepting its late result", async () => {
  let oldSignal: AbortSignal | undefined, finishOld!: (saved: boolean) => void, finishNew!: (saved: boolean) => void;
  const oldSave = (signal: AbortSignal) => { oldSignal = signal; return new Promise<boolean>(resolve => { finishOld = resolve; }); };
  const newSave = vi.fn((_signal: AbortSignal) => new Promise<boolean>(resolve => { finishNew = resolve; }));
  const dialog = (name: string, save: (signal: AbortSignal) => Promise<boolean>) => <DocumentCloseDialog name={name} locale="en" failure={null} onKeep={() => {}} onRetry={() => {}} onSaveFile={save} onDiscard={() => {}} />;
  const view = render(dialog("Old", oldSave));
  fireEvent.click(view.getByRole("button", { name: "Save as file" }));
  view.rerender(dialog("New", newSave));
  expect(oldSignal?.aborted).toBe(true);
  fireEvent.click(view.getByRole("button", { name: "Save as file" }));
  expect(newSave).toHaveBeenCalledTimes(1);
  await act(async () => { finishOld(true); });
  expect(view.queryByRole("button", { name: "Discard and continue" })).toBeNull();
  await act(async () => { finishNew(true); });
  expect(view.getByRole("button", { name: "Discard and continue" })).toBeTruthy();
});
