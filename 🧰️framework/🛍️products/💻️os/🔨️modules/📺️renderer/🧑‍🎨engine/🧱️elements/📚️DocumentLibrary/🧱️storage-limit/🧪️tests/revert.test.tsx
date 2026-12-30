// @vitest-environment jsdom
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import fixture from "./revert.json";
import savedCases from "./saved-copy.json";

const controls = vi.hoisted(() => {
  const state = { reached: true, explained: false, lost: false };
  return { forget: vi.fn(), snapshot: () => state, subscribe: () => () => {} };
});
vi.mock("../🟦️.ts", async (original) => {
  const actual = await original<typeof import("../🟦️.ts")>();
  return { ...actual, storageLimitV1: { ...actual.storageLimitV1, snapshot: controls.snapshot, subscribe: controls.subscribe, forgetUnstored: controls.forget } };
});
import { StorageLimitNoticeV1 } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); vi.restoreAllMocks(); controls.forget.mockReset(); });

it.each(fixture.locales)("keeps the unload guard and offers retry in $locale after failed cleanup", async ({ locale, failure }) => {
  const pending = Promise.withResolvers<void>(), next = Promise.withResolvers<void>();
  controls.forget.mockReturnValueOnce(pending.promise).mockReturnValueOnce(next.promise);
  const original = window, confirm = vi.fn(() => true), reload = vi.fn(), remove = vi.fn(original.removeEventListener.bind(original));
  const view = render(createElement(StorageLimitNoticeV1, { locale }, createElement("span", null, "content")));
  vi.stubGlobal("window", { confirm, location: { reload }, removeEventListener: remove, addEventListener: original.addEventListener.bind(original) });
  const button = view.container.querySelector<HTMLButtonElement>('[data-semio-storage-limit-action="revert"]')!;
  await act(async () => { button.click(); button.click(); });
  expect(confirm).toHaveBeenCalledTimes(1);
  expect(controls.forget).toHaveBeenCalledTimes(1);
  expect(button.disabled).toBe(true);
  await act(async () => { pending.reject(new Error("storage failed")); await pending.promise.catch(() => {}); });
  expect(view.getByRole("alert").textContent).toBe(failure);
  expect(button.disabled).toBe(false);
  expect(remove).not.toHaveBeenCalledWith("beforeunload", expect.any(Function));
  expect(reload).not.toHaveBeenCalled();
  await act(async () => { button.click(); });
  expect(confirm).toHaveBeenCalledTimes(2);
  expect(controls.forget).toHaveBeenCalledTimes(2);
  await act(async () => { next.resolve(); await next.promise; });
  expect(remove).toHaveBeenCalledWith("beforeunload", expect.any(Function));
  expect(reload).toHaveBeenCalledTimes(1);
  vi.unstubAllGlobals();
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
  expect((view.container.querySelector('[data-semio-storage-limit-action="revert"]') as HTMLButtonElement).disabled).toBe(true);
  expect(controls.forget).not.toHaveBeenCalled();
  await act(async () => { pending.resolve(true); await pending.promise; });
  expect(button.disabled).toBe(false);
  await act(async () => { button.click(); });
  expect(view.getByRole("alert").textContent).toBe(partial);
  await act(async () => { button.click(); });
  expect(view.getByRole("alert").textContent).toBe(failed);
  await act(async () => { button.click(); });
  expect(view.queryByRole("alert")).toBeNull();
  expect(controls.forget).not.toHaveBeenCalled();
  expect(remove).not.toHaveBeenCalledWith("beforeunload", expect.any(Function));
  expect(window.dispatchEvent(new Event("beforeunload", { cancelable: true }))).toBe(false);
});

it("does not offer a saved file without a stored document", () => {
  const view = render(createElement(StorageLimitNoticeV1, { locale: "en" }, createElement("span", null, "content")));
  expect(view.queryByRole("button", { name: "Download last saved version" })).toBeNull();
});
