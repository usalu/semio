// @vitest-environment jsdom
import * as React from "../../../⚛️react-port/🟦️.ts";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { ArchiveImportProgressV1 } from "./🟦️.tsx";
import type { TaskManagerDocumentTransferV1, TaskManagerTaskV1 } from "../../../🧵️TaskManager/🟦️.tsx";

afterEach(cleanup);
it("shows the owned import, observed replay, cancellation and removal", () => {
  const abort = new AbortController();
  let transfer: TaskManagerDocumentTransferV1 = { id: "one", file: "saved.semio", pluginId: "p", startedAtMs: 1, progress: { completed: 5, total: 10, text: "5/10" }, cancelling: false, intent: "archive-import" };
  const entries = { current: new Map([["one", { transfer, abort }]]) };
  const tasks = { current: [{ id: "documentTransfer:one" }] as readonly TaskManagerTaskV1[] };
  const listeners = { current: new Set<() => void>() };
  const publish = () => { tasks.current = [...tasks.current]; for (const listener of listeners.current) listener(); };
  render(<ArchiveImportProgressV1 entries={entries} tasks={tasks} listeners={listeners} locale="en" />);
  expect(screen.getByText("Importing document: saved.semio")).toBeTruthy();
  expect(screen.getByRole("progressbar").getAttribute("value")).toBe("5");
  transfer = { ...transfer, progress: { completed: 99, total: null, text: "99/?" }, archiveLoad: { instanceId: 1, operation: 1, state: "running" } };
  act(() => { entries.current.set("one", { transfer, abort }); publish(); });
  expect(screen.getByText("99 work units")).toBeTruthy();
  expect(screen.getByRole("progressbar").hasAttribute("value")).toBe(false);
  fireEvent.click(screen.getByText("Cancel"));
  expect(abort.signal.aborted).toBe(true);
  act(() => { entries.current.delete("one"); tasks.current = []; for (const listener of listeners.current) listener(); });
  expect(screen.queryByRole("progressbar")).toBeNull();
});


it("does not show unrelated tasks and localizes an active cancellation", () => {
  const abort = new AbortController();
  const other: TaskManagerDocumentTransferV1 = { id: "other", file: "other", pluginId: "p", startedAtMs: 1, progress: null, cancelling: false };
  const transfer: TaskManagerDocumentTransferV1 = { ...other, id: "one", file: "saved", intent: "archive-import", cancelling: true };
  const entries = { current: new Map([["other", { transfer: other, abort }], ["one", { transfer, abort }]]) };
  const tasks = { current: [{ id: "documentTransfer:other" }, { id: "documentTransfer:one" }] as readonly TaskManagerTaskV1[] };
  render(<ArchiveImportProgressV1 entries={entries} tasks={tasks} listeners={{ current: new Set() }} locale="de" />);
  expect(screen.queryByText(/other/)).toBeNull();
  expect(screen.getByText("Dokument wird importiert: saved")).toBeTruthy();
  expect((screen.getByText("Wird abgebrochen…") as HTMLButtonElement).disabled).toBe(true);
});
