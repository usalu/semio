import { protect } from "./protection.ts";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import { DocumentLibraryV1, type DocumentLibraryPropsV1 } from "../../🟦️.tsx";
import cases from "../🧫️fixtures/change-cancel.json";
afterEach(cleanup);
it.each(cases)("handles duplicate $outcome after cancellation", async ({ outcome, copy, alert }) => {
  const entry = { id: "house", name: "House", changedAt: 0 };
  let entries = [entry], signal: AbortSignal | undefined;
  const pending = Promise.withResolvers<string>();
  const duplicate = vi.fn((_id: string, _name: string, given?: AbortSignal) => { signal = given; return pending.promise; });
  const library = { list: async (options?: { deleted?: boolean }) => options?.deleted ? [] : entries, subscribe: () => () => {}, thumbnail: async () => null, duplicate } as unknown as DocumentLibraryPropsV1["library"];
  render(<DocumentLibraryV1 library={library} locale="en" activeId={null} heldElsewhere={async () => new Set()} protect={protect} open={async () => {}} create={async () => {}} openArchive={async () => {}} />);
  await waitFor(() => expect(screen.getByRole("button", { name: "Duplicate “House”" })).toBeTruthy());
  fireEvent.click(screen.getByRole("button", { name: "Duplicate “House”" }));
  expect(signal).toBeInstanceOf(AbortSignal);
  fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  expect(signal!.aborted).toBe(true);
  await act(async () => {
    if (outcome === "commit") { entries = [...entries, { id: "copy", name: "House (copy)", changedAt: 0 }]; pending.resolve("copy"); }
    else pending.reject(outcome === "cancel" ? signal!.reason : new Error("failed"));
  });
  await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select ? = 'commit' as copy, ? = 'failure' as alert").get(outcome, outcome) as { copy: number; alert: number };
  expect(Boolean(oracle.copy)).toBe(copy); expect(Boolean(oracle.alert)).toBe(alert);
  expect(screen.queryByRole("button", { name: "Open “House (copy)”" }) !== null).toBe(copy);
  if (copy) expect(document.activeElement).toBe(screen.getByRole("button", { name: "Open “House (copy)”" }));
  expect(screen.queryByRole("alert") !== null).toBe(alert);
});
it("does not offer cancellation for an atomic removal", async () => {
  const entry = { id: "house", name: "House", changedAt: 0 }, pending = Promise.withResolvers<void>();
  const library = { list: async (options?: { deleted?: boolean }) => options?.deleted ? [] : [entry], subscribe: () => () => {}, thumbnail: async () => null, remove: () => pending.promise } as unknown as DocumentLibraryPropsV1["library"];
  render(<DocumentLibraryV1 library={library} locale="en" activeId={null} heldElsewhere={async () => new Set()} protect={protect} open={async () => {}} create={async () => {}} openArchive={async () => {}} />);
  await waitFor(() => expect(screen.getByRole("button", { name: "Delete “House”" })).toBeTruthy());
  fireEvent.click(screen.getByRole("button", { name: "Delete “House”" }));
  expect(screen.getByText("Working…")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
  await act(async () => pending.resolve());
});
