/** 🛟️ A stopped program ends in the last saved document or in a notice that offers a backup, a new document and the last working copy. */
// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { BrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { createDocumentOpeningV1, documentLoadedWholeV1, RECOVERY_HEALTHY_MS, forgetRecoveryStopsV1, noteRecoveryStopV1, RECOVERY_EARLY_STOP_MS, RECOVERY_WINDOW_MS, recoveryRepeatsV1, rememberRecoveryDocumentV1, recoveryRestoreV1, recoveryStoppedTextV1 } from "../🟦️.ts";
import { BrowserRecoveryKeeperV1, BrowserRecoveryPanelV1, DocumentOpeningGateV1 } from "../🟦️.tsx";
import stopped from "./🔣️stopped.json";
import replacement from "./🔣️replacement.json";
import { JSDOM } from "jsdom";
import { Blob as PlatformBlob } from "node:buffer";
import { DatabaseSync } from "node:sqlite";
import incompleteBackups from "./incomplete-backups.json";
import { webcrypto } from "node:crypto";
import { takeRecoveryIntentV1 } from "../../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import { libraryRecoveryV1, type LibraryRecoveryV1 } from "../📚️library/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1, type BrowserBlobsV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { withBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { askRecoveryRestoreV1, recoveryDocumentV1, recoveryStorageV1 } from "../🟦️.ts";

const copies = (bytes?: Uint8Array) => ({ read: async () => bytes, write: async () => undefined });
const folder = { read: async () => new Uint8Array([1]), list: async () => [{ documentId: "older" }] } as unknown as BrowserFolderV1;
const panel = (locale: string, more: { onForget?: (id: string) => void; reload?: () => void; copy?: Uint8Array } = {}) =>
  render(<BrowserRecoveryPanelV1 folder={folder} path="/@browser/x" appId="s.cad.cad" open={null} onForget={more.onForget ?? (() => undefined)} onRestore={async () => true} copies={copies(more.copy)} locale={locale} reload={more.reload ?? (() => undefined)} />);

afterEach(() => {
  try { cleanup(); } finally { vi.useRealTimers(); }

  vi.unstubAllGlobals();
  localStorage.clear();
  sessionStorage.clear();
});

describe("recovery without a server", () => {

  it("renders recovery when acquiring browser storage throws", async () => {
    const local = Object.getOwnPropertyDescriptor(globalThis, "localStorage")!, session = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage")!;
    for (const kind of ["localStorage", "sessionStorage"]) Object.defineProperty(globalThis, kind, { configurable: true, get: () => { throw new Error("security"); } });
    try {
      expect(recoveryDocumentV1(recoveryStorageV1("localStorage"))).toBeNull();
      const store = vi.fn(async () => { throw new Error("unexpected store access"); });
      const library = libraryRecoveryV1({ key: "entry", saved: true }, store);
      await expect(library.leave("entry")).rejects.toThrow("browser-document.preference-unavailable");
      expect(store).not.toHaveBeenCalled();
      render(<><BrowserRecoveryKeeperV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} library={library} /><BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={library} locale="en" /></>);
      expect(screen.getByRole("alert")).toBeTruthy();
    } finally { Object.defineProperty(globalThis, "localStorage", local); Object.defineProperty(globalThis, "sessionStorage", session); }
  });

  it("does not create or reload from a volatile recovery intent", async () => {
    const descriptor = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage")!, items = new Map<string, string>();
    const storage = { [Symbol.for("semio.storage.volatile")]: true, getItem: (key: string) => items.get(key) ?? null, setItem: (key: string, value: string) => { items.set(key, value); }, removeItem: (key: string) => { items.delete(key); } };
    Object.defineProperty(globalThis, "sessionStorage", { configurable: true, value: storage });
    try {
      const store = vi.fn(async () => { throw new Error("unexpected store access"); });
      const library = libraryRecoveryV1(null, store, localStorage, async () => "fresh");
      await expect(library.leave("entry")).rejects.toThrow("browser-document.preference-unavailable");
      expect(store).not.toHaveBeenCalled();
    } finally { Object.defineProperty(globalThis, "sessionStorage", descriptor); }
  });

  it("counts only two recent early stops in a row as the document's doing", () => {
    const stop = (atMs: number, pageMs: number) => noteRecoveryStopV1(sessionStorage, { atMs, pageMs, opening: false });
    stop(1_000, 5_000);
    expect(recoveryRepeatsV1(sessionStorage, 1_000)).toBe(false);
    stop(2_000, RECOVERY_EARLY_STOP_MS + 1);
    stop(3_000, 5_000);
    expect(recoveryRepeatsV1(sessionStorage, 3_000)).toBe(false);
    stop(4_000, 5_000);
    expect(recoveryRepeatsV1(sessionStorage, 4_000)).toBe(true);
    expect(recoveryRepeatsV1(sessionStorage, 4_001 + RECOVERY_WINDOW_MS)).toBe(false);
    forgetRecoveryStopsV1(sessionStorage);
    expect(recoveryRepeatsV1(sessionStorage, 4_000)).toBe(false);
  });

  it("says of a stopped program only what is true of its stops, in both languages", () => {
    for (const { name, opening, restorable, says } of stopped) {
      sessionStorage.clear();
      for (const value of opening) noteRecoveryStopV1(sessionStorage, { atMs: 1_000, pageMs: 2_000, opening: value });
      for (const locale of ["en", "de"] as const) expect(recoveryStoppedTextV1(sessionStorage, 1_000, restorable, locale), name).toBe(says[locale]);
    }
  });

  it("restarts by reloading and always offers the saved document as a download, in both languages", () => {
    const reload = vi.fn();
    panel("de", { reload });
    expect(screen.getByRole("alert").textContent).toContain("Der Editor wurde beendet");
    expect(screen.queryByText("Neues Dokument")).toBeNull();
    screen.getByText("Sicherung herunterladen");
    fireEvent.click(screen.getByText("Neu starten"));
    expect(reload).toHaveBeenCalledTimes(1);
  });

  it("downloads the drawing the library keeps, with its files, instead of the bare archive of a folder", () => {
    const storedBackup = vi.fn(async () => {});
    rememberRecoveryDocumentV1(globalThis.localStorage, { key: "k", path: "/@browser/x", documentId: "d" });
    render(<BrowserRecoveryPanelV1 folder={folder} path="/@browser/x" appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} locale="en" storedBackup={storedBackup} />);
    fireEvent.click(screen.getByText("Download backup"));
    expect(storedBackup).toHaveBeenCalledTimes(1);
  });

  it("keeps a saved state as working copy only after the program went on for a while", async () => {
    vi.useFakeTimers();
    const written: [string, number][] = [];
    let version = 0;
    const reading = { read: async () => new Uint8Array([++version]) } as unknown as BrowserFolderV1;
    render(<BrowserRecoveryKeeperV1 folder={reading} path="/@browser/x" appId="s.cad.cad" open={{ documentId: "one", saved: true }} onForget={() => undefined} onRestore={async () => true} copies={{ read: async () => undefined, write: async (key, bytes) => void written.push([key, bytes[0]!]) }} />);
    await vi.advanceTimersByTimeAsync(RECOVERY_HEALTHY_MS);
    expect(written).toEqual([]);
    await vi.advanceTimersByTimeAsync(RECOVERY_HEALTHY_MS);
    expect(written).toEqual([[expect.stringContaining("one"), 1]]);
  });

  it("offers a new document and the last working copy when the document stops the program again and again", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "/@browser/x/one", path: "/@browser/x", documentId: "one" });
    for (const atMs of [Date.now(), Date.now()]) noteRecoveryStopV1(sessionStorage, { atMs, pageMs: 2_000, opening: true });
    const forgotten: string[] = [];
    const reload = vi.fn();
    panel("en", { copy: new Uint8Array([7]), onForget: (id) => forgotten.push(id), reload });
    screen.getByText("New document");
    screen.getByText("Download backup");
    fireEvent.click(await screen.findByText("Open last working state"));
    await waitFor(() => expect(reload).toHaveBeenCalled());
    expect(forgotten).toEqual(["older", "one"]);
    expect(recoveryRestoreV1(sessionStorage)).toBe("/@browser/x/one");
    expect(recoveryRepeatsV1(sessionStorage, Date.now())).toBe(false);
  });
});

describe("a saved document that does not load whole", () => {

  it("is complete only when the program holds every member the archive names", () => {
    const member = (id: string, size: number) => ({
      ordinal: 1,
      reference: { artifact_id: id, artifact_kind: "drawing", standard: "semio", subset: "draft" },
      owner: { parent: { artifact_id: "root", artifact_kind: "document", standard: "semio", subset: "draft" }, slot: "parts", child_id: id },
      envelope_pack: new Uint8Array(size),
    });
    const saved = { members: [member("a", 3), member("b", 3)] };
    expect(documentLoadedWholeV1(saved, { members: [member("b", 9), member("a", 1)] })).toBe(true);
    expect(documentLoadedWholeV1(saved, { members: [member("a", 3)] })).toBe(false);
    expect(documentLoadedWholeV1(saved, null)).toBe(false);
  });

  it("says the real phase with the record counters, asks after a minute without movement, and offers the original afterwards", async () => {
    vi.useFakeTimers();
    const opening = createDocumentOpeningV1();
    const forgotten: string[] = [];
    const reload = vi.fn();
    render(
      <DocumentOpeningGateV1 folder={folder} path="/@browser/x" appId="s.cad.cad" locale="de" onForget={(id) => forgotten.push(id)} opening={opening} reload={reload}>
        <p>editor</p>
      </DocumentOpeningGateV1>,
    );
    act(() => opening.loading("one", { original: new Uint8Array([1]), steps: 400 }));
    expect(screen.getByRole("status").textContent).toContain("Ihr Dokument wird gelesen");
    act(() => opening.counted("one", 3, 9));
    expect(screen.getByRole("status").textContent).toContain("bisher 3");
    expect(screen.getByRole("status").textContent).toContain("400 Schritte");
    expect(screen.getByRole("status").textContent).not.toContain("%");
    await act(async () => void (await vi.advanceTimersByTimeAsync(59_000)));
    expect(screen.queryByText("Weiter warten")).toBeNull();
    await act(async () => void (await vi.advanceTimersByTimeAsync(2_000)));
    expect(screen.getByRole("status").textContent).toContain("ungewöhnlich lange");
    screen.getByText("Sicherung herunterladen");
    fireEvent.click(screen.getByText("Weiter warten"));
    expect(screen.queryByText("Weiter warten")).toBeNull();
    act(() => opening.counted("one", 9, 9));
    expect(screen.getByRole("status").textContent).toContain("neu aufgebaut");
    act(() => opening.drawing("one"));
    expect(screen.getByRole("status").textContent).toContain("Wird gezeichnet");
    expect(opening.held("one")).toBe(true);
    act(() => opening.failed("one", new Uint8Array([1])));
    act(() => {
      opening.opened("one");
      opening.counted("one", 1, 9);
    });
    expect(screen.getByRole("alert").textContent).toContain("nicht vollständig geöffnet");
    expect(opening.held("one")).toBe(true);
    screen.getByText("Sicherung herunterladen");
    fireEvent.click(screen.getByText("Erneut versuchen"));
    expect(reload).toHaveBeenCalledTimes(1);
    expect(forgotten).toEqual([]);
  });

  it.each([["en", "Cancel", "Cancelling opening…"], ["de", "Abbrechen", "Öffnen wird abgebrochen…"]])("cancels the owned load once and displays real progress in %s", (locale, label, cancelling) => {
    const opening = createDocumentOpeningV1(), cancel = vi.fn();
    render(<DocumentOpeningGateV1 folder={folder} path="/@browser/x" appId="s.cad.cad" locale={locale} onForget={() => undefined} opening={opening}><p>editor</p></DocumentOpeningGateV1>);
    act(() => opening.loading("one", { cancel }));
    expect(screen.getByRole("progressbar").getAttribute("value")).toBeNull();
    act(() => opening.counted("one", 3, 9));
    expect([screen.getByRole("progressbar").getAttribute("value"), screen.getByRole("progressbar").getAttribute("max")]).toEqual(["3", "9"]);
    const button = screen.getByRole("button", { name: label });
    fireEvent.click(button); fireEvent.click(button);
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(button).toHaveProperty("disabled", true);
    expect(screen.getByRole("status").textContent).toContain(cancelling);
    act(() => opening.opened("one"));
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("only disarms the current exact load owner", () => {
    const opening = createDocumentOpeningV1(), older = vi.fn(), current = vi.fn();
    render(<DocumentOpeningGateV1 folder={folder} path="/@browser/x" appId="s.cad.cad" locale="en" onForget={() => undefined} opening={opening}><p>editor</p></DocumentOpeningGateV1>);
    act(() => { opening.loading("one", { cancel: older }); opening.loading("one", { cancel: current }); opening.disarm("one", older); });
    expect(screen.getByRole("button", { name: "Cancel" })).toBeTruthy();
    act(() => opening.disarm("one", current));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    act(() => opening.cancel());
    expect([older.mock.calls.length, current.mock.calls.length]).toEqual([0, 0]);
  });

  it("lets the editor through once the load ended whole", () => {
    const opening = createDocumentOpeningV1();
    render(
      <DocumentOpeningGateV1 folder={folder} path="/@browser/x" appId="s.cad.cad" locale="en" onForget={() => undefined} opening={opening}>
        <p>editor</p>
      </DocumentOpeningGateV1>,
    );
    act(() => opening.loading("one"));
    act(() => opening.opened("one"));
    expect(screen.queryByRole("status")).toBeNull();
    expect(opening.held("one")).toBe(false);
  });

  const library = (more: Partial<LibraryRecoveryV1> = {}): LibraryRecoveryV1 => ({ open: { key: "entry-1", saved: true }, copy: async () => new Uint8Array([9]), states: async () => null, download: async () => true, leave: async () => undefined, ...more });
  const keeper = (held: LibraryRecoveryV1, onRestore = async () => true) => render(<BrowserRecoveryKeeperV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={onRestore} library={held} />);

  it("ignores superseded backup results and reports a current save failure", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    const first = Promise.withResolvers<boolean>(), second = Promise.withResolvers<boolean>(), third = Promise.withResolvers<boolean>();
    const download = vi.fn().mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise).mockReturnValueOnce(third.promise);
    const held = library({ download }), logged = vi.spyOn(console, "error").mockImplementation(() => {});
    render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="draw" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={held} locale="en" />);
    try {
      const button = screen.getByRole("button", { name: "Download backup" });
      fireEvent.click(button); fireEvent.click(button);
      await act(async () => { second.resolve(true); });
      await act(async () => { first.resolve(false); });
      expect(screen.queryByText("The backup was saved without some images.")).toBeNull();
      fireEvent.click(button); await act(async () => { third.reject(new Error("unavailable")); });
      expect(screen.getByRole("status").textContent).toBe("The backup could not be saved.");
    } finally { logged.mockRestore(); }
  });

  it("remembers the library document on screen and restores its copy into another one", async () => {
    keeper(library());
    await waitFor(() => expect(recoveryDocumentV1(localStorage)).toEqual({ key: "library:entry-1", path: "library", documentId: "entry-1" }));
    cleanup();
    askRecoveryRestoreV1(sessionStorage, "library:entry-1");
    const restored: number[] = [];
    keeper(library({ open: { key: "entry-2", saved: true } }), async (...request: unknown[]) => { restored.push(...new Uint8Array(await new Promise<ArrayBuffer>((resolve) => { const reader = new FileReader(); reader.onload = () => resolve(reader.result as ArrayBuffer); reader.readAsArrayBuffer(request[0] as File); }))); (request[1] as () => void)(); return true; });
    await waitFor(() => expect(restored).toEqual([9]));
  });

  it("offers the library's copy and starts a new library document instead of one that keeps stopping the program", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    for (const atMs of [Date.now(), Date.now()]) noteRecoveryStopV1(sessionStorage, { atMs, pageMs: 2_000, opening: true });
    const left: string[] = [], reload = vi.fn(), held = library({ leave: async (key) => void left.push(key) });
    render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={{ read: held.copy.bind(held, "entry-1"), write: async () => undefined }} library={held} locale="en" reload={reload} />);
    fireEvent.click(await screen.findByText("New document"));
    await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
    expect(left).toEqual(["entry-1"]);
  });

  it("does not copy a recovery target into a tab duplicated while creation is pending", async () => {
    let release!: () => void, started!: () => void;
    const creating = new Promise<void>((resolve) => { release = resolve; }), entered = new Promise<void>((resolve) => { started = resolve; });
    const store = async () => ({ list: async () => [{ id: "entry-1", schema: "drawing" }] });
    const held = libraryRecoveryV1(null, store as never, localStorage, async () => { started(); await creating; return "fresh"; });
    const pending = held.leave("entry-1");
    const duplicate = new JSDOM("", { url: "https://example.test" });
    try {
      await entered;
      for (let index = 0; index < sessionStorage.length; index++) { const key = sessionStorage.key(index)!; duplicate.window.sessionStorage.setItem(key, sessionStorage.getItem(key)!); }
      expect(takeRecoveryIntentV1(() => duplicate.window.sessionStorage)).toBeNull();
      release(); await pending;
      expect(takeRecoveryIntentV1(() => sessionStorage)).toBe("fresh");
    } finally { release(); duplicate.window.close(); }
  });

  it("does not copy a restore request into a tab duplicated while creation is pending", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    let release!: () => void, started!: () => void;
    const creating = new Promise<void>((resolve) => { release = resolve; }), entered = new Promise<void>((resolve) => { started = resolve; });
    const store = async () => ({ list: async () => [{ id: "entry-1", schema: "drawing" }], read: async () => ({ bytes: new Uint8Array([2]), savedAt: 2, recovered: false }), proven: async () => ({ bytes: new Uint8Array([1]), savedAt: 1 }), previous: async () => null });
    const library = libraryRecoveryV1(null, store as never, localStorage, async () => { started(); await creating; return "fresh"; }), reload = vi.fn();
    const duplicate = new JSDOM("", { url: "https://example.test" });
    try {
      render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={library} locale="en" reload={reload} />);
      fireEvent.click(await screen.findByText(/^Restore the last state that opened/)); await entered;
      for (let index = 0; index < sessionStorage.length; index++) { const key = sessionStorage.key(index)!; duplicate.window.sessionStorage.setItem(key, sessionStorage.getItem(key)!); }
      expect(recoveryRestoreV1(duplicate.window.sessionStorage)).toBeNull();
      expect(takeRecoveryIntentV1(() => duplicate.window.sessionStorage)).toBeNull();
      release(); await waitFor(() => expect(reload).toHaveBeenCalledOnce());
      expect(recoveryRestoreV1(sessionStorage)).toBe("library:entry-1");
      expect(takeRecoveryIntentV1(() => sessionStorage)).toBe("fresh");
    } finally { release(); duplicate.window.close(); }
  });

  it("clears a restore request if the final startup intent is refused", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    const descriptor = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage")!, actual = sessionStorage;
    const storage = { getItem: (key: string) => actual.getItem(key), removeItem: (key: string) => actual.removeItem(key), setItem: (key: string, value: string) => { if (key.endsWith(":recovery")) throw new Error("quota"); actual.setItem(key, value); } };
    Object.defineProperty(globalThis, "sessionStorage", { configurable: true, value: storage });
    const store = async () => ({ list: async () => [{ id: "entry-1", schema: "drawing" }], read: async () => ({ bytes: new Uint8Array([2]), savedAt: 2, recovered: false }), proven: async () => ({ bytes: new Uint8Array([1]), savedAt: 1 }), previous: async () => null });
    const library = libraryRecoveryV1(null, store as never, localStorage, async () => "fresh"), reload = vi.fn(), logged = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={library} locale="en" reload={reload} />);
      fireEvent.click(await screen.findByText(/^Restore the last state that opened/));
      await waitFor(() => expect(logged).toHaveBeenCalled());
      expect(recoveryRestoreV1(actual)).toBeNull();
      expect(takeRecoveryIntentV1(() => actual)).toBeNull();
      expect(reload).not.toHaveBeenCalled();
    } finally { logged.mockRestore(); Object.defineProperty(globalThis, "sessionStorage", descriptor); }
  });

  it("refuses recovery reload if tab storage becomes unavailable during creation", async () => {
    const descriptor = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage")!, shared = new Map<string, string>();
    let release!: () => void, started!: () => void;
    const creating = new Promise<void>((resolve) => { release = resolve; }), entered = new Promise<void>((resolve) => { started = resolve; });
    const store = async () => ({ list: async () => [{ id: "entry-1", schema: "drawing" }] });
    const held = libraryRecoveryV1(null, store as never, { setItem: (key, value) => { shared.set(key, value); } }, async () => { started(); await creating; return "fresh"; });
    const pending = held.leave("entry-1");
    try {
      await entered;
      Object.defineProperty(globalThis, "sessionStorage", { configurable: true, get: () => { throw new Error("security"); } });
      release(); await expect(pending).rejects.toThrow("browser-document.preference-unavailable");
      expect(shared.size).toBe(0);
    } finally { release(); Object.defineProperty(globalThis, "sessionStorage", descriptor); }
  });

  it("takes the last proven state from the library store and points the next start at a new entry", async () => {
    const created: string[] = [], stored = new Map<string, string>();
    const store = async () => ({ proven: async () => null, previous: async () => ({ revision: 1, savedAt: 1, bytes: new Uint8Array([4]) }), list: async () => [{ id: "entry-1", schema: "drawing" }] });
    const held = libraryRecoveryV1(null, store as never, { setItem: (key, value) => void stored.set(key, value) }, async (_name, schema) => { created.push(`fresh:${schema}`); return "fresh"; });
    expect(await held.copy("entry-1")).toEqual(new Uint8Array([4]));
    await held.leave("entry-1");
    expect(created).toEqual(["fresh:drawing"]);
    expect([...stored.values()]).toEqual(["fresh"]);
    expect(takeRecoveryIntentV1(() => sessionStorage)).toBe("fresh");
    expect(takeRecoveryIntentV1(() => sessionStorage)).toBeNull();
  });

  it.each(incompleteBackups)("reports incomplete recovery backup in $locale: available=$available", async ({ locale, available, warning }) => {
    vi.stubGlobal("Blob", PlatformBlob); vi.stubGlobal("crypto", webcrypto);
    const store = await createBrowserStoreV1(memoryRecordStoreV1());
    const locks = { request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" } as Lock) } as Pick<LockManager, "request">;
    const image = new TextEncoder().encode("TEST_IMAGE"), archive = new TextEncoder().encode("TEST_ARCHIVE");
    const blobs: BrowserBlobsV1 = { get: async () => available ? { hash: "image", mediaType: "image/png", encoding: "identity", bytes: image } : undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
    await browserLibraryV1(store, blobs, () => "entry-1", locks).create("Drawing", "drawing");
    await withActiveBrowserCustodyV1(store, locks, "entry-1", ({ custody }) => store.write("entry-1", archive, null, { custody, references: ["image"] }));
    const saved: Uint8Array[] = [];
    const held = libraryRecoveryV1(null, async () => store, localStorage, async () => "unused", () => blobs, async (_, bytes) => { saved.push(bytes); });
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    const view = render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="draw" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={held} locale={locale} />);
    try {
      fireEvent.click(await screen.findByRole("button", { name: /Download|herunterladen/u }));
      await waitFor(() => expect(saved).toHaveLength(1));
      await waitFor(() => expect(Boolean(screen.queryByText(warning))).toBe(!available));
      const output = new TextDecoder().decode(saved[0]); expect(output).toContain("TEST_ARCHIVE");
      using db = new DatabaseSync(":memory:");const oracle = db.prepare("select ? = 0 as warn").get(Number(available)) as { warn: number };
      expect(Boolean(screen.queryByText(warning))).toBe(Boolean(oracle.warn)); expect(output.includes("TEST_IMAGE")).toBe(available);
    } finally { view.unmount(); store.close(); }
  });

  it("downloads the newest stored state and restores the older one that opened into a new entry, naming both with their times", async () => {
    vi.stubGlobal("Blob", PlatformBlob);
    vi.stubGlobal("crypto", webcrypto);
    let at = 1_700_000_000_000;
    const store = await createBrowserStoreV1(memoryRecordStoreV1(), { now: () => (at += 60_000) });
    const locks = { request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" } as Lock) } as Pick<LockManager, "request">;
    const blobs: BrowserBlobsV1 = { get: async () => undefined, pin: async () => {}, hold: async (_holder, hashes) => hashes, acknowledge: async () => ({ released: 0, retained: 0 }) };
    await browserLibraryV1(store, blobs, () => replacement.source, locks).create(replacement.name, replacement.schema);
    const opened = new TextEncoder().encode(replacement.opened), newest = new TextEncoder().encode(replacement.newest);
    await withActiveBrowserCustodyV1(store, locks, replacement.source, async ({ custody }) => {
      const first = await store.write(replacement.source, opened, null, { custody });
      if (!first.ok) throw new Error(first.reason);
      expect(await store.prove(replacement.source, opened)).toBe(true);
      const next = await store.write(replacement.source, newest, first.revision, { custody });
      expect(next.ok).toBe(true);
    });
    const saved: string[] = [], pointer = new Map<string, string>();
    const create = browserLibraryV1(store, blobs, () => replacement.replacement, locks).create;
    const held = libraryRecoveryV1(null, async () => store, { setItem: (key, value) => void pointer.set(key, value) }, create, () => blobs, async (_, bytes) => void saved.push(new TextDecoder().decode(bytes)));
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    const reload = vi.fn();
    render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={{ read: () => held.copy("entry-1"), write: async () => undefined }} library={held} locale="en" reload={reload} />);
    const latest = await screen.findByText(/^Download the latest state \(.+\)$/u), restore = screen.getByText(/^Restore the last state that opened \(.+\)$/u);
    expect(latest.textContent!.split("(")[1]).not.toBe(restore.textContent!.split("(")[1]);
    fireEvent.click(latest);
    await waitFor(() => expect(saved).toHaveLength(1));
    expect(saved[0]).toContain(replacement.newest);
    expect(saved[0]).not.toContain(replacement.opened);
    fireEvent.click(restore);
    await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
    expect(await held.copy(replacement.source)).toEqual(opened);
    expect((await store.read(replacement.source))!.bytes).toEqual(newest);
    expect((await store.list()).map((entry) => entry.id).sort()).toEqual(replacement.expectedIds);
    expect(await store.read(replacement.replacement)).toBeNull();
    expect(await withBrowserCustodyV1(locks, replacement.replacement, permit => store.readCustody(replacement.replacement, permit))).toMatchObject({ state: "active", generation: 1 });
    expect(takeRecoveryIntentV1(() => sessionStorage)).toBe(replacement.replacement);
  });

  it("offers no restore while the newest state is the one that opened, in German too", async () => {
    rememberRecoveryDocumentV1(localStorage, { key: "library:entry-1", path: "library", documentId: "entry-1" });
    render(<BrowserRecoveryPanelV1 folder={folder} path={null} appId="s.cad.cad" open={null} onForget={() => undefined} onRestore={async () => true} copies={copies()} library={library({ states: async () => ({ savedAt: 1_700_000_000_000, earlier: false, openedAt: null }) })} locale="de" />);
    await screen.findByText(/^Neuesten Stand herunterladen \(/u);
    expect(screen.queryByText(/wiederherstellen/u)).toBeNull();
  });
});
