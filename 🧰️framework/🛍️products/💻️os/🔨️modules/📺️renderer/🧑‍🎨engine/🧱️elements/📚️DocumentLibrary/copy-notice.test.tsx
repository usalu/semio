import * as React from "react";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import Ajv from "ajv";
import { documentNoticeV1, saveWithNoticeV1 } from "./💾️save-notice/🟦️.ts";
import { BrowserSaveStateV1 } from "./💾️save-state/🟦️.tsx";
import { TransientNotice, type TransientNoticeViewV1 } from "../🏛️ShellHost/🍞️transient-notice/🟦️.tsx";
import cases from "./copy-notice.json";

afterEach(() => { cleanup(); vi.useRealTimers(); });
it.each(cases)("renders $word as an urgent localized notice in $locale", (row) => {
  expect(new Ajv().validate({ type: "object", required: ["locale", "word", "text", "close", "kind", "role"], properties: { locale: { enum: ["en", "de"] }, word: { enum: ["copyKept", "copyFailed", "saveFileFailed"] }, text: { type: "string", minLength: 1 }, close: { type: "string", minLength: 1 }, kind: { enum: ["warning", "error"] }, role: { const: "alert" } } }, row)).toBe(true);
  const notice = documentNoticeV1(row.locale, row.word as "copyKept" | "copyFailed" | "saveFileFailed");
  expect(notice.message).toBe(row.text); expect(notice.kind).toBe(row.kind);
  render(<TransientNotice notice={{ id: 1, ...notice }} closeLabel={row.close} onClose={() => {}} />);
  const alert = screen.getByRole(row.role); expect(alert.getAttribute("aria-live")).toBe("assertive"); expect(alert.textContent).toContain(row.text);
  expect(screen.getByRole("button", { name: `${row.close}: ${row.text}` })).toBeTruthy();
});

it.each(["en", "de"])("lost-writer Save File failure is visible, and picker cancellation is silent in %s", async locale => {
  let reject = true;
  function View() {
    const [notice, setNotice] = React.useState<TransientNoticeViewV1 | null>(null);
    const save = async () => { if (reject) throw Error("archive unavailable"); return false; };
    return <><BrowserSaveStateV1 locale={locale} handover="lost" onTakeOver={() => {}} onSaveFile={() => void saveWithNoticeV1(locale, save, value => setNotice({ id: 1, ...value }))} />{notice && <TransientNotice notice={notice} closeLabel={locale === "de" ? "Schließen" : "Close"} onClose={() => setNotice(null)} />}</>;
  }
  render(<View />); const button = screen.getByRole("button", { name: locale === "de" ? "Als Datei speichern" : "Save as file" });
  fireEvent.click(button); const alert = await screen.findByRole("alert");
  expect(alert.textContent).toContain(cases.find(row => row.locale === locale && row.word === "saveFileFailed")!.text);
  fireEvent.click(screen.getByRole("button", { name: new RegExp(locale === "de" ? "Schließen" : "Close") }));
  reject = false; fireEvent.click(button); await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
});


it.each(["copyKept", "copyFailed", "saveFileFailed"] as const)("keeps %s visible for the alert duration", word => {
  vi.useFakeTimers(); const closed = vi.fn(), notice = documentNoticeV1("en", word);
  render(<TransientNotice notice={{ id: 1, ...notice }} closeLabel="Close" onClose={closed} />);
  act(() => vi.advanceTimersByTime(4_000)); expect(closed).not.toHaveBeenCalled();
  act(() => vi.advanceTimersByTime(6_000)); expect(closed).toHaveBeenCalledTimes(1);
});


it.each(["en", "de"])("lost-writer copy refusal shows its error on the real control in %s", async locale => {
  const { openBrowserRetainedCopyV1 } = await import("./🚪️opening/🟦️.ts");
  const { createBrowserStoreV1, memoryRecordStoreV1 } = await import("../../../../🏪️store/🌐️browser-store/🟦️.ts");
  const { browserLibraryV1 } = await import("../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
  const store = await createBrowserStoreV1(memoryRecordStoreV1()), bytes = new Uint8Array(8 * 1024 * 1024 + 1), discarded = vi.fn();
  bytes[0] = 23; await store.create("source", "Original", "s.draw"); await store.write("source", bytes, null);
  const library = browserLibraryV1(store, { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => {} }, () => "copy");
  function View() {
    const [notice, setNotice] = React.useState<TransientNoticeViewV1 | null>(null);
    const copy = async () => {
      let kept = false;
      try {
        await openBrowserRetainedCopyV1({ start: async () => ({ identity: async () => "fresh", copy: async () => { throw Error("native-copy-refused"); }, archive: async () => bytes, discard: discarded, load: async () => {}, attach: async () => true, publish: async () => true }) }, library, { name: "Original", schema: "s.draw", archive: bytes }, async () => {}, new AbortController().signal, () => { kept = true; }, async () => true);
      } catch { setNotice({ id: 1, ...documentNoticeV1(locale, kept ? "copyKept" : "copyFailed") }); }
    };
    return <><BrowserSaveStateV1 locale={locale} handover="lost" onTakeOver={() => {}} onSaveFile={() => {}} onOpenCopy={() => void copy()} />{notice && <TransientNotice notice={notice} closeLabel="Close" onClose={() => {}} />}</>;
  }
  render(<View />); fireEvent.click(screen.getByRole("button", { name: locale === "de" ? "Als Kopie öffnen" : "Open as a copy" }));
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toContain(cases.find(row => row.locale === locale && row.word === "copyFailed")!.text);
  expect(discarded).toHaveBeenCalledTimes(1); expect((await library.list()).map(row => row.id)).toEqual(["source"]);
  expect((await store.read("source"))!.bytes[0]).toBe(23);
});
