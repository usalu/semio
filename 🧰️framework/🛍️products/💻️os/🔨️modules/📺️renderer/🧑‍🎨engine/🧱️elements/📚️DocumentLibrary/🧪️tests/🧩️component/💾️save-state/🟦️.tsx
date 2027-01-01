import * as React from "../../../../⚛️react-port/🟦️.ts";
import { createBrowserTabV1 } from "../../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { takeOverSelectedDocumentV1 } from "../../../🪝️shell/🤝️takeover/🟦️.ts";
/** 🧪️ The top-bar save state says in words, per language, whether the document is stored and offers the ways out. */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, describe, expect, it, vi } from "vitest";
import i18next from "i18next";
import { readFileSync } from "node:fs";
import { BrowserSaveStateV1, type BrowserSaveStatePropsV1 } from "../../../💾️save-state/🟦️.tsx";
import { documentLibraryTextV1 } from "../../../🟦️.tsx";
import { saveFailureTextV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import cases from "../../🧫️fixtures/💾️save-state/🔣️.json" with { type: "json" };
import takeoverFlight from "../../🧫️fixtures/takeover-single-flight.json" with { type: "json" };
import recoveryFlight from "../../🧫️fixtures/recovery-action-status.json" with { type: "json" };

afterEach(cleanup);

describe.each(["en", "de"] as const)("BrowserSaveStateV1 in %s", (locale) => {
  it.each(cases)("$name", async (row) => {
    const onTakeOver = vi.fn(), onSaveFile = vi.fn(), actions = row.actions as readonly ("takeOver" | "save")[];
    render(<BrowserSaveStateV1 locale={locale} {...row.state as Partial<BrowserSaveStatePropsV1>} onTakeOver={onTakeOver} onSaveFile={onSaveFile} />);
    const status = screen.getByRole("status"), buttons = [...status.querySelectorAll("button")];
    expect(status.getAttribute("data-semio-save-state")).toBe(row.attribute);
    const words = row.state.failure ? saveFailureTextV1(row.state.failure, locale) : row[locale]!;
    expect(words.length).toBeGreaterThan(0);
    expect(status.querySelector("span")!.textContent).toBe(words);
    expect(buttons.map((button) => button.textContent)).toEqual(actions.map((action) => documentLibraryTextV1(locale, action)));
    for (const button of buttons) await act(async () => { fireEvent.click(button); });
    expect(onTakeOver).toHaveBeenCalledTimes(actions.includes("takeOver") ? 1 : 0);
    expect(onSaveFile).toHaveBeenCalledTimes(actions.includes("save") ? 1 : 0);
  });
});

it.each(["en", "de"] as const)("matches the independent locale oracle for unavailable takeover in %s", async locale => {
  const row = cases.find(item => item.name === "takeover temporarily unavailable")!;
  const oracle = i18next.createInstance();
  await oracle.init({ lng: locale, fallbackLng: false, resources: { en: { translation: { busy: row.en } }, de: { translation: { busy: row.de } } } });
  render(<BrowserSaveStateV1 locale={locale} viewer handover="busy" onTakeOver={() => {}} onSaveFile={() => {}} />);
  expect(screen.getByRole("status").querySelector("span")!.textContent).toBe(oracle.t("busy"));
});

it.each(takeoverFlight)("admits one takeover while pending in $locale", async ({ locale, pending }) => {
  const oracle = i18next.createInstance();
  await oracle.init({ lng: locale, fallbackLng: false, resources: { en: { translation: { pending: takeoverFlight[0]!.pending } }, de: { translation: { pending: takeoverFlight[1]!.pending } } } });
  expect(oracle.t("pending")).toBe(pending);
  const finished = Promise.withResolvers<void>();
  const onTakeOver = vi.fn(() => finished.promise);
  render(<BrowserSaveStateV1 locale={locale} viewer onTakeOver={onTakeOver} onSaveFile={() => {}} />);
  const button = screen.getByRole("button") as HTMLButtonElement;
  act(() => { fireEvent.click(button); fireEvent.click(button); });
  expect(onTakeOver).toHaveBeenCalledTimes(1);
  expect(button.disabled).toBe(true);
  expect(screen.getByRole("status").querySelector("span")!.textContent).toBe(pending);
  await act(async () => { finished.resolve(); });
  await waitFor(() => expect(button.disabled).toBe(false));
});

it.each(recoveryFlight)("announces and serializes recovery actions in $locale", async ({ locale, save, copy }) => {
  const oracle = i18next.createInstance();
  await oracle.init({ lng: locale, fallbackLng: false, resources: { [locale]: { translation: { save, copy } } } });
  const held = Promise.withResolvers<void>();
  const onOpenCopy = vi.fn(() => held.promise), onSaveFile = vi.fn();
  render(<BrowserSaveStateV1 locale={locale} handover="lost" onTakeOver={() => {}} onSaveFile={onSaveFile} onOpenCopy={onOpenCopy} />);
  const status = screen.getByRole("status");
  const [saveButton, copyButton] = [...status.querySelectorAll("button")];
  copyButton!.focus();
  act(() => { fireEvent.click(copyButton!); fireEvent.click(copyButton!); fireEvent.click(saveButton!); });
  expect(copyButton!.disabled).toBe(false);
  expect(copyButton!.getAttribute("aria-disabled")).toBe("true");
  expect(document.activeElement).toBe(copyButton);
  expect(onOpenCopy).toHaveBeenCalledOnce();
  expect(onSaveFile).not.toHaveBeenCalled();
  expect(status.querySelector("span")!.textContent).toBe(oracle.t("copy"));
  expect(status.getAttribute("aria-busy")).toBe("true");
  expect(saveButton!.disabled).toBe(true);
  await act(async () => { held.resolve(); });
  expect(status.getAttribute("aria-busy")).toBe("false");
  fireEvent.click(saveButton!);
  expect(status.querySelector("span")!.textContent).toBe(oracle.t("save"));
  await waitFor(() => expect(copyButton!.disabled).toBe(false));
});

it("allows takeover retry after a rejected request", async () => {
  const pending = Promise.withResolvers<void>();
  const onTakeOver = vi.fn().mockImplementationOnce(() => pending.promise).mockResolvedValue(undefined);
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    render(<BrowserSaveStateV1 locale="en" viewer onTakeOver={onTakeOver} onSaveFile={() => {}} />);
    const button = screen.getByRole("button") as HTMLButtonElement;
    fireEvent.click(button);
    expect(button.disabled).toBe(true);
    await act(async () => { pending.reject(new Error("unavailable")); });
    await waitFor(() => expect(button.disabled).toBe(false));
    await act(async () => { fireEvent.click(button); });
    expect(onTakeOver).toHaveBeenCalledTimes(2);
  } finally { log.mockRestore(); }
});

it("keeps the shell takeover pending through the editor reopen", () => {
  const shell = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx", "utf8");
  const start = shell.indexOf("const takeOver =");
  expect(start).toBeGreaterThan(-1);
  const action = shell.slice(start, shell.indexOf("async function presentFile", start));
  expect(action).toContain('takeOverSelectedDocumentV1');
  expect(action).toContain('reopenV1(id, "editor", current)');
  const helper = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🤝️takeover/🟦️.ts", "utf8");
  expect(helper).toContain('await tab.takeOver(id)');
  expect(helper).toContain('await ports.reopen(id,');
});

it("shows retryable status when real tab protection cannot acquire a lock", async () => {
  const denied = { request: async () => { throw new DOMException("denied", "SecurityError"); } };
  const channel = { postMessage() {}, addEventListener() {}, close() {} };
  const tab = createBrowserTabV1({ tab: "reader", locks: denied as never, channel, store: { claim: async () => 1 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  const failed = vi.fn();
  function View() {
    const [handover, setHandover] = React.useState<"busy" | undefined>();
    return <BrowserSaveStateV1 locale="en" viewer handover={handover} onTakeOver={() => takeOverSelectedDocumentV1({ current: () => "a", tab: async () => tab, releaseUnused: async () => {}, reopen: async () => true, busy: () => setHandover("busy"), failed })} onSaveFile={() => {}} />;
  }
  render(<View />);
  fireEvent.click(screen.getByRole("button"));
  await waitFor(() => expect(screen.getByRole("status").textContent).toContain("This document cannot be taken over yet. Try again."));
  expect(failed).toHaveBeenCalledTimes(1);
  await waitFor(() => expect((screen.getByRole("button") as HTMLButtonElement).disabled).toBe(false));
});
