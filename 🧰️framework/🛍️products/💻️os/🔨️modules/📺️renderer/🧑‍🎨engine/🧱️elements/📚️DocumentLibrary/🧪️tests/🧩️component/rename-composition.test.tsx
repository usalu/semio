import { protect } from "./protection.ts";
import { cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import { DocumentLibraryV1, type DocumentLibraryPropsV1 } from "../../🟦️.tsx";
import cases from "../🧫️fixtures/rename-composition.json";

afterEach(cleanup);

it.each(cases)("preserves rename on Escape while composing=$composing", async ({ composing, editing }) => {
  const entry = { id: "house", name: "House", changedAt: 0 };
  const library = { list: async (options?: { deleted?: boolean }) => options?.deleted ? [] : [entry], subscribe: () => () => {}, thumbnail: async () => null, rename: vi.fn() } as unknown as DocumentLibraryPropsV1["library"];
  render(<DocumentLibraryV1 library={library} locale="en" activeId={null} heldElsewhere={async () => new Set()} protect={protect} open={async () => {}} create={async () => {}} openArchive={async () => {}} />);
  await waitFor(() => expect(screen.getByRole("button", { name: "Rename “House”" })).toBeTruthy());
  fireEvent.click(screen.getByRole("button", { name: "Rename “House”" }));
  const input = screen.getByRole("textbox") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "House draft" } });
  fireEvent.keyDown(input, { key: "Escape", isComposing: composing });
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select ? as editing").get(Number(composing)) as { editing: number };
  expect(Boolean(oracle.editing)).toBe(editing);
  expect(screen.queryByRole("textbox") !== null).toBe(editing);
  if (editing) expect(input.value).toBe("House draft");
  expect(library.rename).not.toHaveBeenCalled();
});
