// @vitest-environment jsdom
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import fixture from "./revert.json";
import savedCases from "./saved-copy.json";

const controls = vi.hoisted(() => {
  const state = { reached: true, explained: false, lost: false };
  return { snapshot: () => state, subscribe: () => () => {} };
});
vi.mock("../🟦️.ts", async (original) => {
  const actual = await original<typeof import("../🟦️.ts")>();
  return { ...actual, storageLimitV1: { ...actual.storageLimitV1, snapshot: controls.snapshot, subscribe: controls.subscribe } };
});
import { StorageLimitNoticeV1 } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); vi.restoreAllMocks(); });

it.each(fixture.locales)("keeps the document open without unowned deletion in $locale", ({ locale }) => {
  const view = render(createElement(StorageLimitNoticeV1, { locale }, createElement("span", null, "content")));
  expect(view.container.querySelector('[data-semio-storage-limit-action="revert"]')).toBeNull();
  expect(window.dispatchEvent(new Event("beforeunload", { cancelable: true }))).toBe(false);
});

it.each(savedCases)("downloads a saved version without discarding in $locale", async ({ locale, label, partial, failed }) => {
  const pending = Promise.withResolvers<boolean>();
  const save = vi.fn().mockReturnValueOnce(pending.promise).mockResolvedValueOnce(false).mockRejectedValueOnce(new Error("unreadable")).mockRejectedValueOnce(new DOMException("cancelled", "AbortError"));
  const remove = vi.spyOn(window, "removeEventListener");
  const view = render(createElement(StorageLimitNoticeV1, { locale, onSaveStored: save }, createElement("span", null, "content")));
  const button = view.getByRole("button", { name: label }) as HTMLButtonElement;
  await act(async () => { button.click(); button.click(); });
  expect(save).toHaveBeenCalledTimes(1);
  expect(button.disabled).toBe(true);
  expect(view.container.querySelector('[data-semio-storage-limit-action="revert"]')).toBeNull();
  await act(async () => { pending.resolve(true); await pending.promise; });
  expect(button.disabled).toBe(false);
  await act(async () => { button.click(); });
  expect(view.getByRole("alert").textContent).toBe(partial);
  await act(async () => { button.click(); });
  expect(view.getByRole("alert").textContent).toBe(failed);
  await act(async () => { button.click(); });
  expect(view.queryByRole("alert")).toBeNull();
  expect(remove).not.toHaveBeenCalledWith("beforeunload", expect.any(Function));
  expect(window.dispatchEvent(new Event("beforeunload", { cancelable: true }))).toBe(false);
});

it("does not offer a saved file without a stored document", () => {
  const view = render(createElement(StorageLimitNoticeV1, { locale: "en" }, createElement("span", null, "content")));
  expect(view.queryByRole("button", { name: "Download last saved version" })).toBeNull();
});
