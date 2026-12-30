import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { StorageLimitNoticeV1 } from "../🟦️.tsx";
import { storageLimitTextV1 } from "../🟦️.ts";
import cases from "./notice.json";

const store = vi.hoisted(() => ({
  current: { reached: true, explained: false, lost: false },
  forgetUnstored: vi.fn(), seen: vi.fn(), export: vi.fn(), explained: vi.fn(),
}));
vi.mock("../🟦️.ts", async importOriginal => ({
  ...await importOriginal<typeof import("../🟦️.ts")>(),
  storageLimitV1: { ...store, subscribe: () => () => {}, snapshot: () => store.current },
}));

afterEach(() => { cleanup(); vi.restoreAllMocks(); });

it.each(cases)("groups bounded recovery actions in $locale and preserves the unload guard on failure", async ({locale,actions}) => {
  store.current = { reached: true, explained: false, lost: false };
  store.forgetUnstored.mockRejectedValueOnce(new Error("storage"));
  vi.spyOn(window, "confirm").mockReturnValue(true);
  const { getByRole } = render(<StorageLimitNoticeV1 locale={locale}><span /></StorageLimitNoticeV1>);
  const dialog = getByRole("alertdialog");
  expect(dialog.getAttribute("aria-labelledby")).toBeTruthy();
  expect(dialog.querySelector("[data-shared-border-frame]")).toBeTruthy();
  const buttons = [...dialog.querySelectorAll("button")];
  expect(buttons.map(b=>b.dataset.semioStorageLimitAction)).toEqual(actions);
  fireEvent.click(buttons[0]!);
  expect(store.export).toHaveBeenCalledWith("svg");
  fireEvent.click(buttons[3]!);
  await waitFor(() => expect(getByRole("alert").textContent).toBeTruthy());
  expect(window.dispatchEvent(new Event("beforeunload", { cancelable: true }))).toBe(false);
});

it("keeps the lost-step notice available after a failed acknowledgement", async () => {
  store.current = { reached: false, explained: false, lost: true };
  store.seen.mockRejectedValueOnce(new Error("storage"));
  const { getByRole } = render(<StorageLimitNoticeV1 locale="de"><span /></StorageLimitNoticeV1>);
  fireEvent.click(getByRole("button"));
  await waitFor(() => expect(getByRole("alert").textContent).toBeTruthy());
  expect(getByRole("button").hasAttribute("disabled")).toBe(false);
});


it.each([
  { locale: "en", result: false, key: "saveStoredPartial" },
  { locale: "de", result: false, key: "saveStoredPartial" },
  { locale: "en", result: "fail", key: "saveStoredFailed" },
  { locale: "de", result: "fail", key: "saveStoredFailed" },
] as const)("reports stored-file $key in $locale", async ({ locale, result, key }) => {
  store.current = { reached: true, explained: false, lost: false };
  const save = vi.fn(async () => { if (result === "fail") throw new Error("save"); return result; });
  const { getByRole } = render(<StorageLimitNoticeV1 locale={locale} onSaveStored={save}><span /></StorageLimitNoticeV1>);
  const dialog = getByRole("alertdialog");
  const button = dialog.querySelector<HTMLButtonElement>('[data-semio-storage-limit-action="save-stored"]')!;
  fireEvent.click(button);
  await waitFor(() => expect(getByRole("alert").textContent).toBe(storageLimitTextV1(locale, key)));
  expect(button.disabled).toBe(false);
  expect(save).toHaveBeenCalledTimes(1);
});

it("keeps recovery actions disabled while the stored file is being saved", async () => {
  store.current = { reached: true, explained: false, lost: false };
  let finish!: (saved: boolean) => void;
  const save = vi.fn(() => new Promise<boolean>(resolve => { finish = resolve; }));
  const { getByRole, queryByRole } = render(<StorageLimitNoticeV1 locale="en" onSaveStored={save}><span /></StorageLimitNoticeV1>);
  const buttons = [...getByRole("alertdialog").querySelectorAll<HTMLButtonElement>("button")];
  fireEvent.click(buttons.find(button => button.dataset.semioStorageLimitAction === "save-stored")!);
  expect(buttons.every(button => button.disabled)).toBe(true);
  finish(true);
  await waitFor(() => expect(buttons.every(button => !button.disabled)).toBe(true));
  expect(queryByRole("alert")).toBeNull();
});
