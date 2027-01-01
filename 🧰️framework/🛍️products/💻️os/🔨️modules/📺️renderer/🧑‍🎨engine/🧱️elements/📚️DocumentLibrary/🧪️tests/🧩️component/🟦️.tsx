/** 🧪️ `📚️DocumentLibrary` over the library on the memory record store: listing, keyboard, undo, final removal, files, failures, and the shell-path opening sequence. */
import { protect } from "./protection.ts";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { Blob as PlatformBlob } from "node:buffer";
import { useLayoutEffect } from "react";
import { DatabaseSync } from "node:sqlite";
import Ajv from "ajv";
import { followNewerV1 } from "../../🧭️session/🟦️.ts";
import viewerRevisions from "./🩺️start-watch/viewer-revisions.json" with { type: "json" };
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DocumentLibraryV1, type DocumentLibraryPropsV1 } from "../../🟦️.tsx";
import { createBrowserDocumentV1, openBrowserDocumentV1, type BrowserDocumentOpeningPortV1 } from "../../🚪️opening/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1, type BrowserStoreChannelV1, type BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserTabV1, documentsHeldElsewhereV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json" with { type: "json" };
import visibility from "../🧫️fixtures/visibility.json" with { type: "json" };
import scrollCustody from "../🧫️fixtures/thumbnail-scroll-custody.json" with { type: "json" };
import listRetry from "../🧫️fixtures/list-retry.json" with { type: "json" };
import catalogueBurst from "../🧫️fixtures/catalogue-read-burst.json" with { type: "json" };
import trashCollapseConfirmation from "../🧫️fixtures/trash-collapse-confirmation.json" with { type: "json" };
import removeFocus from "../🧫️fixtures/remove-focus.json" with { type: "json" };
import thumbnailRetry from "../🧫️fixtures/thumbnail-read-retry.json" with { type: "json" };
import cancelExport from "../🧫️fixtures/cancel-export.json" with { type: "json" };
import busyRename from "../🧫️fixtures/busy-rename.json" with { type: "json" };
import delayedFocus from "../🧫️fixtures/delayed-focus.json" with { type: "json" };
import previewHead from "../🧫️fixtures/preview-head.json" with { type: "json" };
import previewStability from "../🧫️fixtures/preview-stability.json" with { type: "json" };
import renameFocus from "../🧫️fixtures/rename-focus.json" with { type: "json" };
import trashUndo from "../🧫️fixtures/trash-undo.json" with { type: "json" };
import externalUndo from "../🧫️fixtures/external-undo.json" with { type: "json" };
import protectedRemovePurge from "../🧫️fixtures/protected-remove-purge.json" with { type: "json" };
import savePickerStage from "../🧫️fixtures/save-picker-stage.json" with { type: "json" };
import portableHandoff from "../🧫️fixtures/portable-handoff.json" with { type: "json" };
import handoffFocus from "../🧫️fixtures/handoff-focus.json" with { type: "json" };
import busyTrashActions from "../🧫️fixtures/busy-trash-actions.json" with { type: "json" };
import libraryLocale from "../🧫️fixtures/library-locale.json" with { type: "json" };
import renameFocusSchema from "../🧫️fixtures/rename-focus.schema.json" with { type: "json" };

beforeEach(() => { vi.stubGlobal("Blob", PlatformBlob); });
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

const custodyLocks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
const seeded = async (count: number, channel?: BrowserStoreChannelV1) => {
  let at = 1_000_000, next = 0;
  const records = memoryRecordStoreV1();
  const store = await createBrowserStoreV1(records, { now: () => at--, ...(channel === undefined ? {} : { channel }) });
  const library = browserLibraryV1(store, blobs, () => `id-${next++}`, custodyLocks);
  for (let number = 0; number < count; number++) {
    const id = await library.create(corpus.name.replace("{number}", String(number)), "drawing");
    await withActiveBrowserCustodyV1(store, custodyLocks, id, (scope) => store.write(id, new TextEncoder().encode(`bytes ${number}`), null, { custody: scope.custody }));
  }
  return { store, library, records };
};
const fileSave = (write: (name: string, bytes: Uint8Array) => Promise<boolean> = async () => true) => vi.fn(async (name: string, prepare: () => Promise<Uint8Array>, _description: string, signal: AbortSignal, onWrite: () => void) => {
  const bytes = await prepare();
  if (signal.aborted) return false;
  onWrite();
  return write(name, bytes);
});
const mount = (library: DocumentLibraryPropsV1["library"], more: Partial<DocumentLibraryPropsV1> = {}) => {
  const props: DocumentLibraryPropsV1 = { library, locale: "en", activeId: null, protect, open: vi.fn(async () => {}), create: vi.fn(async () => {}), openArchive: vi.fn(async () => {}), files: { save: fileSave(), open: vi.fn(async () => null) }, ...more };
  return { props, view: render(<DocumentLibraryV1 {...props} />) };
};
const within = (area: Element, label: string) => [...area.querySelectorAll("button")].find((found) => found.textContent === label || found.getAttribute("aria-label") === label)!;
const button = (name: string) => screen.getByRole("button", { name });
const shown = async <T,>(find: () => T): Promise<T> => { await waitFor(() => void find()); return find(); };
const findByRole = (role: string, options?: { name: string }) => shown(() => screen.getByRole(role, options));
const findByText = (matcher: RegExp) => shown(() => screen.getByText(matcher));

describe("DocumentLibraryV1", () => {
  it.each(["cancel", "unmount"] as const)("ignores a late save picker after %s", async (stop) => {
    const { library, store } = await seeded(1), selected = Promise.withResolvers<{createWritable(): Promise<{write(): Promise<void>; close(): Promise<void>; abort(): Promise<void>}>}>();
    const file = vi.fn(library.file), createWritable = vi.fn(async () => ({ write: async () => {}, close: async () => {}, abort: async () => {} }));
    Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: () => selected.promise });
    const { view } = mount({ ...library, file }, { files: undefined });
    try {
      fireEvent.click(await findByRole("button", { name: "Save “Drawing 0” as a file" }));
      if (stop === "cancel") { fireEvent.click(await findByRole("button", { name: "Cancel" })); await waitFor(() => expect(screen.queryByText("Working…")).toBeNull()); }
      else view.unmount();
      await act(async () => { selected.resolve({ createWritable }); });
      expect(file).not.toHaveBeenCalled(); expect(createWritable).not.toHaveBeenCalled();
    } finally { view.unmount(); store.close(); delete (window as Window & {showSaveFilePicker?: unknown}).showSaveFilePicker; }
  });

  it("opens the native save picker before waiting for a delayed archive", async () => {
    const { library, store } = await seeded(1), archive = Promise.withResolvers<Uint8Array>();
    const file = vi.fn(() => archive.promise), picker = vi.fn(async () => ({ createWritable: async () => ({ write: async () => {}, close: async () => {}, abort: async () => {} }) }));
    Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: picker });
    const { view } = mount({ ...library, file }, { files: undefined });
    try {
      fireEvent.click(await findByRole("button", { name: "Save “Drawing 0” as a file" }));
      expect(picker).toHaveBeenCalledTimes(1);
      archive.resolve(Uint8Array.of(1));
      await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
    } finally { archive.resolve(Uint8Array.of(1)); view.unmount(); store.close(); delete (window as Window & {showSaveFilePicker?: unknown}).showSaveFilePicker; }
  });

  it("cancels an unsettled picker without waiting for a late selection", async () => {
    const {library,store} = await seeded(0), picked = Promise.withResolvers<{name:string;bytes:Uint8Array}|null>();
    const open = vi.fn(library.open), openArchive = vi.fn(async () => {});
    const {view} = mount({...library,open}, {openArchive,files:{save:vi.fn(async () => true),open:() => picked.promise}});
    try {
      fireEvent.click(await findByRole("button", {name:"Open file"}));
      fireEvent.click(await findByRole("button", {name:"Cancel"}));
      await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
      await act(async () => { picked.resolve({name:"late",bytes:new TextEncoder().encode("late")}); });
      expect(open).not.toHaveBeenCalled(); expect(openArchive).not.toHaveBeenCalled();
    } finally { picked.resolve(null); view.unmount(); store.close(); }
  });

  it.each([true, false])("does not import a picked file after cancellation: archive=%s", async (archive) => {
    const { library } = await seeded(0);
    const picked = Promise.withResolvers<{ name: string; bytes: Uint8Array } | null>();
    const open = vi.fn(library.open), openArchive = vi.fn(async () => {});
    mount({ ...library, open }, { openArchive, files: { save: fileSave(), open: () => picked.promise } });
    fireEvent.click(await findByRole("button", { name: "Open file" }));
    fireEvent.click(await findByRole("button", { name: "Cancel" }));
    picked.resolve({ name: "picked", bytes: new TextEncoder().encode(archive ? corpus.archiveFile.magic : "drawing") });
    await waitFor(() => expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull());
    expect(open).not.toHaveBeenCalled();
    expect(openArchive).not.toHaveBeenCalled();
    expect(await library.list()).toEqual([]);
  });

  it.each(["cancel", "unmount"] as const)("stops a portable import on %s before it can publish or switch documents", async (stop) => {
    const { library } = await seeded(0);
    const entered = Promise.withResolvers<void>();
    const open = vi.fn((_bytes: Uint8Array, signal?: AbortSignal) => new Promise<string>((_resolve, reject) => {
      entered.resolve(); expect(signal).toBeInstanceOf(AbortSignal); signal!.addEventListener("abort", () => reject(signal!.reason), { once: true });
    }));
    const switchDocument = vi.fn(async () => {});
    const { view } = mount({ ...library, open }, { open: switchDocument, files: { save: fileSave(), open: vi.fn(async () => ({ name: "picked", bytes: Uint8Array.of(1) })) } });
    fireEvent.click(await findByRole("button", { name: "Open file" }));
    await entered.promise;
    if (stop === "cancel") { fireEvent.click(await findByRole("button", { name: "Cancel" })); await waitFor(() => expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull()); }
    else view.unmount();
    expect(open.mock.calls[0]![1]?.aborted).toBe(true);expect(switchDocument).not.toHaveBeenCalled();expect(await library.list()).toEqual([]);
  });

  it.each(handoffFocus)("preserves focus through $kind handoff: moved=$moved", async ({ kind, moved }) => {
    const { library, store } = await seeded(1), prepared = Promise.withResolvers<void>(), finished = Promise.withResolvers<boolean>();
    const outside = document.createElement("button"); outside.textContent = "Outside"; document.body.append(outside);
    const file = vi.fn(async (id: string, present: undefined, signal: AbortSignal) => { const bytes = await library.file(id, present, signal); await prepared.promise; return bytes; });
    const files = { save: fileSave(() => finished.promise), open: vi.fn(async () => { await prepared.promise; return { name: corpus.archiveFile.name, bytes: new TextEncoder().encode(corpus.archiveFile.magic) }; }) };
    const openArchive = vi.fn(async () => { await finished.promise; });
    const { view } = mount({ ...library, file }, { files, openArchive });
    try {
      const origin = await findByRole("button", { name: kind === "save" ? "Save “Drawing 0” as a file" : "Open file" });
      origin.focus(); fireEvent.click(origin);
      const cancel = await findByRole("button", { name: "Cancel" }); cancel.focus();
      await act(async () => { prepared.resolve(); });
      await waitFor(() => expect(kind === "save" ? files.save : openArchive).toHaveBeenCalledTimes(1));
      const working = screen.getByText("Working…");
      expect(document.activeElement).toBe(working);
      if (moved) outside.focus();
      await act(async () => { finished.resolve(true); });
      await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select case when ? then 'outside' else 'origin' end as target").get(Number(moved)) as { target: string };
      expect(oracle.target).toBe(moved ? "outside" : "origin");
      expect(document.activeElement).toBe(moved ? outside : origin);
    } finally { view.unmount(); store.close(); outside.remove(); }
  });

  it.each(savePickerStage)("reports $outcome after the save picker takes over", async ({ outcome, alert }) => {
    const { library } = await seeded(1), prepared = Promise.withResolvers<void>(), saved = Promise.withResolvers<boolean>();
    const file = vi.fn(async (id: string, present: undefined, signal: AbortSignal) => { const bytes = await library.file(id, present, signal); await prepared.promise; return bytes; });
    const write = vi.fn(() => saved.promise), save = fileSave(write);
    mount({ ...library, file }, { files: { save, open: vi.fn(async () => null) } });
    fireEvent.click(await findByRole("button", { name: "Save “Drawing 0” as a file" }));
    await findByRole("button", { name: "Cancel" });
    await act(async () => { prepared.resolve(); });
    await waitFor(() => expect(write).toHaveBeenCalledTimes(1));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    await act(async () => { if (outcome === "success") saved.resolve(true); else saved.reject(new Error("write refused")); });
    await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
    using sqlite = new DatabaseSync(":memory:");
    const oracle = sqlite.prepare("select ? = 'failure' as alert").get(outcome) as { alert: number };
    expect(Boolean(oracle.alert)).toBe(alert);
    expect(screen.queryByRole("alert") !== null).toBe(alert);
  });

  it("does not start a file save after cancellation while export bytes are prepared", async () => {
    const { library } = await seeded(1);
    const pending = Promise.withResolvers<Uint8Array>();
    const write = vi.fn(async () => true), save = fileSave(write);
    const file = vi.fn((_id: string, _present: unknown, signal?: AbortSignal) => { expect(signal).toBeInstanceOf(AbortSignal); return pending.promise; });
    mount({ ...library, file }, { files: { save, open: vi.fn(async () => null) } });
    fireEvent.click(await findByRole("button", { name: "Save “Drawing 0” as a file" }));
    fireEvent.click(await findByRole("button", { name: "Cancel" }));
    expect(file.mock.calls[0]![2]?.aborted).toBe(true);
    await act(async () => { pending.resolve(Uint8Array.of(1)); });
    await waitFor(() => expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull());
    using sqlite = new DatabaseSync(":memory:");
    const expected = sqlite.prepare("select not ? as started").get(Number(cancelExport.cancelBeforePrepared)) as { started: number };
    expect(Boolean(expected.started)).toBe(cancelExport.saveStarted);
    expect(write.mock.calls.length > 0).toBe(cancelExport.saveStarted);
    expect(await library.list()).toHaveLength(1);
  });

  it.each(portableHandoff)("reports $outcome after the shell takes over a portable import", async ({ outcome, alert }) => {
    const { library, store } = await seeded(0), pending = Promise.withResolvers<void>();
    const openArchive = vi.fn(() => pending.promise);
    mount(library, { openArchive, files: { save: fileSave(), open: vi.fn(async () => ({ name: corpus.archiveFile.name, bytes: new TextEncoder().encode(corpus.archiveFile.magic) })) } });
    fireEvent.click(await findByRole("button", { name: "Open file" }));
    await waitFor(() => expect(openArchive).toHaveBeenCalledTimes(1));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(screen.getByText("Working…")).toBeTruthy();
    await act(async () => { if (outcome === "success") pending.resolve(); else pending.reject(new Error("import refused")); });
    await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
    using sqlite = new DatabaseSync(":memory:");
    const oracle = sqlite.prepare("select ? = 'failure' as alert").get(outcome) as { alert: number };
    expect(Boolean(oracle.alert)).toBe(alert);
    expect(screen.queryByRole("alert") !== null).toBe(alert);
    store.close();
  });

  it("hands a document archive to the shell's import instead of calling it damaged", async () => {
    const { library } = await seeded(1), bytes = new TextEncoder().encode(corpus.archiveFile.magic);
    const { props } = mount(library, { files: { save: fileSave(), open: vi.fn(async () => ({ name: corpus.archiveFile.name, bytes })) } });
    fireEvent.click(await findByRole("button", { name: "Open file" }));
    await waitFor(() => expect(props.openArchive).toHaveBeenCalledTimes(1));
    expect(vi.mocked(props.openArchive).mock.calls[0]![0].name).toBe(corpus.archiveFile.name);
    expect(await library.list()).toHaveLength(1);
    expect(props.open).not.toHaveBeenCalled();
  });

  it("does not delete a document another tab has open, and says so until that tab closes it", async () => {
    const { store, library } = await seeded(2), held = new Map<string, string>();
    const locksOf = (clientId: string) => ({
      async request<T>(name: string, ...rest: readonly unknown[]): Promise<T> {
        const task = rest.at(-1) as (lock: unknown) => Promise<T>;
        if (held.has(name)) return task(null);
        held.set(name, clientId);
        try { return await task({ name }); } finally { held.delete(name); }
      },
      query: async () => ({ held: [...held].map(([name, owner]) => ({ name, clientId: owner })) }),
    });
    const name = `handover-${crypto.randomUUID()}`, firstChannel = new BroadcastChannel(name), secondChannel = new BroadcastChannel(name);
    const first = createBrowserTabV1({ store, locks: locksOf("tab-a") as never, channel: firstChannel, hooks: { handOver: async () => true, handedOver: () => {}, lost: () => {} } });
    const second = createBrowserTabV1({ store, locks: locksOf("tab-b") as never, channel: secondChannel, hooks: { handOver: async () => true, handedOver: () => {}, lost: () => {} } });
    const remove = vi.fn(library.remove);
    mount({ ...library, remove }, { protect: second.protect, heldElsewhere: () => documentsHeldElsewhereV1(locksOf("tab-b") as never), subscribePresence: second.subscribePresence });
    try {
      await findByRole("button", { name: "Open “Drawing 0”" });
      await first.claim("id-0");
      await findByText(/Open in another tab/u);
      fireEvent.click(await findByRole("button", { name: "Delete “Drawing 0”" }));
      expect((await findByRole("alert")).textContent).toMatch(/is open in another tab/u);
      expect(remove).not.toHaveBeenCalled();
      first.release("id-0");
      await waitFor(() => expect(screen.queryByText(/Open in another tab/u)).toBeNull());
      fireEvent.click(button("Delete “Drawing 0”"));
      await waitFor(() => expect(remove).toHaveBeenCalledWith("id-0"));
    } finally { first.release("id-0"); firstChannel.close(); secondChannel.close(); }
  });

  it("discards a stale open status and coalesces changes while a status read is still pending", async () => {
    const { library } = await seeded(1);
    const old = Promise.withResolvers<ReadonlySet<string>>(), latest = Promise.withResolvers<ReadonlySet<string>>();
    const heldElsewhere = vi.fn(() => latest.promise).mockReturnValueOnce(old.promise);
    const changes = new EventTarget();
    mount(library, { heldElsewhere, subscribePresence: notify => {
      changes.addEventListener("presence", notify);
      return () => changes.removeEventListener("presence", notify);
    } });
    await findByRole("button", { name: "Open “Drawing 0”" });
    expect(heldElsewhere).toHaveBeenCalledTimes(1);
    changes.dispatchEvent(new Event("presence"));
    changes.dispatchEvent(new Event("presence"));
    expect(heldElsewhere).toHaveBeenCalledTimes(1);
    await act(async () => { old.resolve(new Set(["id-0"])); });
    expect(heldElsewhere).toHaveBeenCalledTimes(2);
    expect(screen.queryByText(/Open in another tab/u)).toBeNull();
    await act(async () => { latest.resolve(new Set(["id-0"])); });
    await findByText(/Open in another tab/u);
  });

  it.each(["en", "de"] as const)("reports unavailable deletion protection in %s", async (locale) => {
    const { library, store } = await seeded(1);
    const tab = createBrowserTabV1({ store, locks: undefined, channel: new BroadcastChannel(`handover-${crypto.randomUUID()}`), hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
    mount(library, { locale, protect: tab.protect });
    fireEvent.click(await findByRole("button", { name: locale === "en" ? "Delete “Drawing 0”" : "„Drawing 0“ löschen" }));
    const alert = await findByRole("alert");
    expect(alert.textContent).toContain(locale === "en" ? "cannot safely check" : "nicht sicher prüfen");
    expect(alert.textContent).not.toContain(locale === "en" ? "is open in another tab" : "ist in einem anderen Tab offen");
    expect((await library.list()).map(row => row.id)).toEqual(["id-0"]);
  });

  it("refuses deletion when a writer claims after the displayed lock snapshot", async () => {
    const { store, library } = await seeded(1), held = new Map<string, string>();
    const locksOf = (clientId: string) => ({
      async request<T>(name: string, ...rest: readonly unknown[]): Promise<T> {
        const task = rest.at(-1) as (lock: unknown) => Promise<T>;
        if (held.has(name)) return task(null);
        held.set(name, clientId);
        try { return await task({ name }); } finally { held.delete(name); }
      },
      query: async () => ({ held: [...held].map(([name, owner]) => ({ name, clientId: owner })) }),
    });
    const first = createBrowserTabV1({ store, locks: locksOf("writer") as never, channel: new BroadcastChannel(`handover-${crypto.randomUUID()}`), hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
    const second = createBrowserTabV1({ store, locks: locksOf("library") as never, channel: new BroadcastChannel(`handover-${crypto.randomUUID()}`), hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
    const remove = vi.fn(library.remove), snapshot = vi.fn(async () => new Set<string>());
    mount({ ...library, remove }, { protect: second.protect, heldElsewhere: snapshot });
    const deletion = await findByRole("button", { name: "Delete “Drawing 0”" });
    await waitFor(() => expect(snapshot).toHaveBeenCalled());
    expect((await first.claim("id-0")).role).toBe("editor");
    fireEvent.click(deletion);
    expect((await findByRole("alert")).textContent).toMatch(/is open in another tab/u);
    expect(remove).not.toHaveBeenCalled();
    expect((await library.list()).map(row => row.id)).toEqual(["id-0"]);
    expect((await store.read("id-0"))?.bytes).toEqual(new TextEncoder().encode("bytes 0"));
    first.release("id-0");
  });

  it.each(["return", "elsewhere", "closed"] as const)("restores canceled create focus only while appropriate: %s", async (choice) => {
    const pending = Promise.withResolvers<void>();
    const outside = document.createElement("button");
    document.body.append(outside);
    const { view } = mount((await seeded(0)).library, { create: async () => pending.promise });
    const create = await findByRole("button", { name: "New document" });
    create.focus();
    fireEvent.click(create);
    const cancel = await findByRole("button", { name: "Cancel" });
    cancel.focus();
    fireEvent.click(cancel);
    if (choice === "elsewhere") outside.focus();
    if (choice === "closed") { view.unmount(); outside.focus(); }
    pending.resolve();
    if (choice === "return") await waitFor(() => expect(document.activeElement).toBe(create));
    else { await waitFor(() => expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull()); expect(document.activeElement).toBe(outside); }
    outside.remove();
  });

  it.each([true, false])("respects focus movement during library loading: moved=%s", async (moved) => {
    const { library } = await seeded(0), pending = Promise.withResolvers<Awaited<ReturnType<typeof library.list>>>();
    const outside = document.createElement("button");outside.textContent = delayedFocus.outside;document.body.append(outside);
    try {
      if (!moved) outside.focus();
      mount({ ...library, list: () => pending.promise });
      if (moved) outside.focus();
      expect(document.activeElement).toBe(outside);
      await act(async () => { pending.resolve([]); });
      await findByText(/There are no documents yet/u);
      using sqlite = new DatabaseSync(":memory:");
      const expected = sqlite.prepare("select case when ? then ? else ? end as focus").get(Number(moved), delayedFocus.outside, delayedFocus.initial) as { focus: string };
      expect(document.activeElement?.textContent).toBe(expected.focus);
    } finally { outside.remove(); }
  });

  it("coalesces repeated catalogue invalidation while the previous pair is still reading", async () => {
    type Library = DocumentLibraryPropsV1["library"];
    type Entries = Awaited<ReturnType<Library["list"]>>;
    const pairs = catalogueBurst.turns.map(() => [Promise.withResolvers<Entries>(), Promise.withResolvers<Entries>()] as const);
    const calls: [number, number] = [0, 0];
    const listeners = new Set<Parameters<Library["subscribe"]>[0]>();
    const row = {id:"catalogue",name:catalogueBurst.title,schema:"drawing",createdAt:1,changedAt:1,deleted:false};
    const library = {
      list(options?: {deleted?:boolean}) {
        const part = options?.deleted ? 1 : 0;
        return pairs[calls[part]++]?.[part].promise ?? Promise.resolve([]);
      },
      thumbnail:async () => null,
      subscribe(listener:Parameters<Library["subscribe"]>[0]) { listeners.add(listener); return () => listeners.delete(listener); },
    } as unknown as Library;
    const {view} = mount(library);
    try {
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select 1 + sum(value > 0) as pairs from json_each(?)").get(JSON.stringify(catalogueBurst.turns)) as {pairs:number};
      for (const [turn, count] of catalogueBurst.turns.entries()) {
        await waitFor(() => expect(calls).toEqual([catalogueBurst.readPairs[turn], catalogueBurst.readPairs[turn]]));
        act(() => {
          for (let index = 0; index < count; index++) for (const listener of listeners) listener({id:row.id,revision:null});
        });
        expect(calls).toEqual([catalogueBurst.readPairs[turn], catalogueBurst.readPairs[turn]]);
        await act(async () => { pairs[turn]![0].resolve(turn + 1 === oracle.pairs ? [row] : []); });
        expect(calls).toEqual([catalogueBurst.readPairs[turn], catalogueBurst.readPairs[turn]]);
        await act(async () => { pairs[turn]![1].resolve([]); });
      }
      expect(await findByRole("button",{name:`Open “${catalogueBurst.title}”`})).toBeTruthy();
      expect(calls).toEqual([oracle.pairs, oracle.pairs]);
    } finally { view.unmount(); }
  });

  it.each(listRetry)("retries an unreadable library without a change event: $locale", async ({locale, label}) => {
    let failing = true;
    const entry = {id:"recovered",name:"Recovered",schema:"drawing",createdAt:1,changedAt:1,deleted:false};
    const list = vi.fn(async (options?:{deleted?:boolean}) => { if (failing) throw Error("storage unavailable"); return options?.deleted ? [] : [entry]; });
    const library = {list, thumbnail:async () => null, subscribe:() => () => {}} as unknown as DocumentLibraryPropsV1["library"];
    const {view} = mount(library, {locale:locale as "en" | "de"});
    try {
      await waitFor(() => expect(screen.getByRole("alert")).toBeTruthy());
      const retry = await findByRole("button", {name:label});
      expect(list).toHaveBeenCalledTimes(2);
      failing = false; fireEvent.click(retry);
      await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
      await waitFor(() => expect(view.container.querySelector('[data-semio-document-id="recovered"]')).not.toBeNull());
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select ? + ? as reads").get(2, 2) as {reads:number};
      expect(list).toHaveBeenCalledTimes(oracle.reads);
    } finally { view.unmount(); }
  });

  it("explains an empty library in words and offers to start", async () => {
    mount((await seeded(0)).library);
    expect(await findByText(/There are no documents yet/u)).toBeTruthy();
    expect(document.activeElement).toBe(button("New document"));
  });

  it("lists by name and date and walks the list by keyboard", async () => {
    mount((await seeded(corpus.documents)).library);
    await findByRole("button", { name: "Open “Drawing 0”" });
    expect(screen.getAllByRole("listitem")).toHaveLength(corpus.documents);
    expect(document.querySelectorAll('[data-semio-action="open"][tabindex="0"]')).toHaveLength(1);
    expect(document.activeElement).toBe(button("Open “Drawing 0”"));
    for (const step of corpus.walk) {
      fireEvent.keyDown(document.activeElement!, { key: step.press });
      const [action, number] = step.focus.split(":");
      expect((document.activeElement as HTMLElement).dataset.semioFocus).toBe(`${action}:id-${number}`);
    }
  });

  it("loads previews only while their rows are visible", async () => {
    const entries = Array.from({length:visibility.documents}, (_,index) => ({id:`id-${index}`,name:`Drawing ${index}`,schema:"drawing",createdAt:1,changedAt:1,deleted:false}));
    const library = {list:async (options?:{deleted?:boolean}) => options?.deleted ? [] : entries,subscribe:() => () => {}} as unknown as DocumentLibraryPropsV1["library"];
    const store = {close:() => {}};
    const callbacks = new Map<Element, boolean>();
    let deliver: IntersectionObserverCallback = () => {};
    const observe = vi.fn((element: Element) => callbacks.set(element, true));
    const unobserve = vi.fn((element: Element) => { callbacks.delete(element); });
    const observer = vi.fn(function (callback: IntersectionObserverCallback) { deliver = callback; return { observe, unobserve, disconnect: vi.fn() }; });
    vi.stubGlobal("IntersectionObserver", observer);
    let urls = 0;
    const createObjectURL = vi.fn(() => `blob:visible/${++urls}`);
    const revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = revokeObjectURL; });
    const pending = Promise.withResolvers<{bytes:Uint8Array;revision:number} | null>();
    const thumbnail = vi.fn((id: string) => id === visibility.stale ? pending.promise : Promise.resolve({bytes:new TextEncoder().encode("<svg/>"),revision:1}));
    const { view } = mount({ ...library, thumbnail });
    const enter = (id: string, isIntersecting: boolean) => {
      const target = document.querySelector(`[data-semio-document-id="${id}"]`)!;
      expect(callbacks.has(target)).toBe(true);
      act(() => deliver([{ target, isIntersecting } as IntersectionObserverEntry], {} as IntersectionObserver));
    };
    try {
      await findByRole("button", { name: `Open “Drawing ${visibility.documents - 1}”` });
      expect(observer).toHaveBeenCalledTimes(1);
      expect(observe).toHaveBeenCalledTimes(visibility.documents);
      expect(thumbnail).not.toHaveBeenCalled();
      for (const id of visibility.visible) enter(id, true);
      enter(visibility.stale, true);
      await waitFor(() => expect(createObjectURL).toHaveBeenCalledTimes(visibility.visible.length));
      expect(thumbnail.mock.calls.map(([id]) => id)).toEqual([...visibility.visible, visibility.stale]);
      enter(visibility.visible[0]!, false);
      enter(visibility.stale, false);
      expect(revokeObjectURL).toHaveBeenCalledTimes(1);
      pending.resolve({bytes:new TextEncoder().encode("<svg/>"),revision:1});
      await act(async () => { await pending.promise; });
      expect(createObjectURL).toHaveBeenCalledTimes(visibility.visible.length);
      enter(visibility.visible[0]!, true);
      await waitFor(() => expect(createObjectURL).toHaveBeenCalledTimes(visibility.visible.length + 1));
    } finally { view.unmount(); store.close(); }
    expect(unobserve).toHaveBeenCalledTimes(visibility.documents);
    expect(revokeObjectURL).toHaveBeenCalledTimes(visibility.visible.length + 1);
  });


  it("keeps the read limit when a preview row repeatedly leaves and re-enters view", async () => {
    const entry = {id:scrollCustody.row,name:"Drawing",schema:"drawing",createdAt:1,changedAt:1,deleted:false};
    const library = {list:async (options?:{deleted?:boolean}) => options?.deleted ? [] : [entry]} as unknown as DocumentLibraryPropsV1["library"];
    const signals = new EventTarget();
    const first = Promise.withResolvers<{bytes:Uint8Array;revision:number} | null>();
    const second = Promise.withResolvers<{bytes:Uint8Array;revision:number} | null>();
    const latest = new TextEncoder().encode(scrollCustody.settledImage);
    const thumbnail = vi.fn<() => Promise<{bytes:Uint8Array;revision:number} | null>>(async () => ({ bytes:latest,revision:1 }))
      .mockImplementationOnce(() => first.promise).mockImplementationOnce(() => second.promise);
    let deliver: IntersectionObserverCallback = () => {};
    const observer = { observe:vi.fn(),unobserve:vi.fn(),disconnect:vi.fn() };
    vi.stubGlobal("IntersectionObserver",vi.fn(function (callback:IntersectionObserverCallback) {deliver=callback;return observer;}));
    const createObjectURL = vi.fn((_blob:Blob) => "blob:latest-visible");
    const revokeObjectURL = vi.fn();
    vi.stubGlobal("URL",class extends URL {
      static createObjectURL = createObjectURL;
      static revokeObjectURL = revokeObjectURL;
    });
    const {view} = mount({...library,thumbnail,subscribe(listener) {
      const notify = () => listener({id:entry.id,revision:null});
      signals.addEventListener("change",notify);
      return () => signals.removeEventListener("change",notify);
    }});
    try {
      await findByRole("button",{name:"Open “Drawing”"});
      const target = document.querySelector(`[data-semio-document-id="${entry.id}"]`)!;
      const enter = (isIntersecting:boolean) => act(() => deliver([{target,isIntersecting} as IntersectionObserverEntry],observer as unknown as IntersectionObserver));
      enter(true);
      act(() => signals.dispatchEvent(new Event("change")));
      expect(thumbnail).toHaveBeenCalledTimes(scrollCustody.activeLimit);
      for (const visible of scrollCustody.steps) enter(visible);
      using sql = new DatabaseSync(":memory:");
      const {reserved} = sql.prepare("select min(?1,?2 + (select count(*) from json_each(?3) where value=1)) as reserved")
        .get(scrollCustody.activeLimit,2,JSON.stringify(scrollCustody.steps)) as {reserved:number};
      expect(reserved).toBe(scrollCustody.expectedReadsWhileSettling);
      expect(thumbnail).toHaveBeenCalledTimes(reserved);
      expect(createObjectURL).not.toHaveBeenCalled();
      await act(async () => {first.resolve({bytes:new TextEncoder().encode("<svg id='obsolete'/>"),revision:1});});
      await waitFor(() => expect(thumbnail).toHaveBeenCalledTimes(scrollCustody.expectedReadsAfterSettlement));
      await act(async () => {second.resolve({bytes:new TextEncoder().encode("<svg id='obsolete-too'/>"),revision:1});});
      expect(createObjectURL).toHaveBeenCalledTimes(1);
      expect(await createObjectURL.mock.calls[0]![0].text()).toBe(scrollCustody.settledImage);
      expect(target.querySelector("[data-semio-document-thumbnail] img")?.getAttribute("src")).toBe("blob:latest-visible");
      enter(false);
      expect(revokeObjectURL).toHaveBeenCalledWith("blob:latest-visible");
    } finally { view.unmount(); }
  });


  it("clears a same-id row's preview before painting a different library", async () => {
    const row = scrollCustody.storeReplacement;
    const entry = {id:scrollCustody.row,name:"Drawing",schema:"drawing",createdAt:1,changedAt:1,deleted:false};
    const bytes = (text:string) => ({bytes:new TextEncoder().encode(text),revision:1});
    const nextPicture = Promise.withResolvers<ReturnType<typeof bytes>>();
    const base = {list:async (options?:{deleted?:boolean}) => options?.deleted ? [] : [entry],subscribe:() => () => {}} as unknown as DocumentLibraryPropsV1["library"];
    const previous = {...base,thumbnail:async () => bytes(row.previousImage)};
    const next = {...base,thumbnail:() => nextPicture.promise};
    vi.stubGlobal("IntersectionObserver",undefined);
    const createObjectURL = vi.fn((_blob:Blob) => row.nextUrl).mockReturnValueOnce(row.previousUrl);
    const revokeObjectURL = vi.fn();
    vi.stubGlobal("URL",class extends URL {
      static createObjectURL = createObjectURL;
      static revokeObjectURL = revokeObjectURL;
    });
    const inspect = () => document.querySelector("[data-semio-document-thumbnail] img")?.getAttribute("src") ?? null;
    const seenBeforePassiveEffects: (string | null)[] = [];
    function LibraryFrame({library}: {library:DocumentLibraryPropsV1["library"]}) {
      useLayoutEffect(() => { seenBeforePassiveEffects.push(inspect()); }, [library]);
      return <DocumentLibraryV1 library={library} locale="en" activeId={null} protect={protect}
        open={async () => {}} create={async () => {}} openArchive={async () => {}} />;
    }
    const view = render(<LibraryFrame library={previous} />);
    try {
      await waitFor(() => expect(inspect()).toBe(row.previousUrl));
      view.rerender(<LibraryFrame library={next} />);
      expect(seenBeforePassiveEffects.at(-1)).toBeNull();
      expect(revokeObjectURL).toHaveBeenCalledWith(row.previousUrl);
      await act(async () => {nextPicture.resolve(bytes(row.nextImage));});
      await waitFor(() => expect(inspect()).toBe(row.nextUrl));
    } finally { view.unmount(); }
  });

  it("keeps the newest preview without starting a thumbnail read per change", async () => {
    const entry = {id:"id-0",name:"Drawing 0",schema:"drawing",createdAt:1,changedAt:1,deleted:false};
    const library = {list:async (options?:{deleted?:boolean}) => options?.deleted ? [] : [entry]} as unknown as DocumentLibraryPropsV1["library"];
    const store = {close:() => {}};
    const first = Promise.withResolvers<{bytes:Uint8Array;revision:number} | null>(), next = Promise.withResolvers<{bytes:Uint8Array;revision:number} | null>();
    const latest = new TextEncoder().encode("<svg id='latest'/>");
    const thumbnail = vi.fn<() => Promise<{bytes:Uint8Array;revision:number} | null>>(async () => ({bytes:latest,revision:1})).mockImplementationOnce(() => first.promise).mockImplementationOnce(() => next.promise);
    const signals = new EventTarget();
    const createObjectURL = vi.fn((_blob: Blob) => "blob:freshest");
    vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = vi.fn(); });
    const { view } = mount({ ...library, thumbnail, subscribe(onChange) {
      const notify = () => onChange({ id: "id-0", revision: null });
      signals.addEventListener("change", notify);
      return () => signals.removeEventListener("change", notify);
    } });
    try {
      await waitFor(() => expect(thumbnail).toHaveBeenCalledTimes(1));
      act(() => {
        for (let count = 0; count < 10; count++) signals.dispatchEvent(new Event("change"));
      });
      expect(thumbnail).toHaveBeenCalledTimes(2);
      await act(async () => { first.resolve({bytes:new TextEncoder().encode("<svg id='first'/>"),revision:1}); });
      await waitFor(() => expect(thumbnail).toHaveBeenCalledTimes(3));
      await act(async () => { next.resolve({bytes:new TextEncoder().encode("<svg id='second'/>"),revision:1}); });
      expect(createObjectURL).toHaveBeenCalledTimes(1);
      expect(await createObjectURL.mock.calls[0]![0].text()).toBe("<svg id='latest'/>");
      expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:freshest");
    } finally { view.unmount(); store.close(); }
  });

  it("keeps a duplicate-head preview but clears it immediately for a newer head", async () => {
    const id = "preview", entry = { id, name: "Drawing", schema: "drawing", createdAt: 1, changedAt: 1, deleted: false };
    const listeners = new Set<(change: {id:string;revision:number|null}) => void>();
    const pending = Promise.withResolvers<{bytes:Uint8Array;revision:number}|null>();let blocked = false, number = 0;
    let picture: {bytes:Uint8Array;revision:number}|null = {bytes:new TextEncoder().encode(previewHead.before),revision:1};
    const thumbnail = vi.fn(() => blocked ? pending.promise : Promise.resolve(picture));
    const library = { list: async (options?: {deleted?:boolean}) => options?.deleted ? [] : [entry], thumbnail, subscribe: (listener: (change: {id:string;revision:number|null}) => void) => { listeners.add(listener);return () => listeners.delete(listener); } } as unknown as DocumentLibraryPropsV1["library"];
    const signal = (revision:number|null) => act(() => { for (const listener of listeners) listener({id,revision}); });
    const createObjectURL = vi.fn(() => `blob:head/${++number}`), revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = revokeObjectURL; });
    const { view } = mount(library);
    try {
      await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:head/1"));
      blocked = true;signal(1);await waitFor(() => expect(thumbnail).toHaveBeenCalledTimes(2));
      expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:head/1");
      signal(2);await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')).toBeNull());
      expect(revokeObjectURL).toHaveBeenCalledWith("blob:head/1");
      blocked = false;picture = null;await act(async () => { pending.resolve(null); });
      picture = {bytes:new TextEncoder().encode(previewHead.after),revision:2};signal(null);
      await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:head/2"));
      using sqlite = new DatabaseSync(":memory:");
      const result = sqlite.prepare("select case when ? = ? then ? else null end as picture").get(2, 1, previewHead.before) as {picture: string | null};
      expect(result.picture).toBe(previewHead.staleResult);
    } finally { view.unmount();vi.unstubAllGlobals(); }
  });

  it("keeps the existing image when a rename rereads an unchanged persisted preview", async () => {
    const { library, store } = await seeded(1), head = await store.savedSnapshot("id-0");
    expect(await store.setThumbnailForHead("id-0", head!.head, new TextEncoder().encode(previewStability.svg))).toBe(true);
    const createObjectURL = vi.fn(() => "blob:stable"), revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = revokeObjectURL; });
    const thumbnail = vi.fn(library.thumbnail), { view } = mount({ ...library, thumbnail });
    try {
      await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')).not.toBeNull());
      await library.rename("id-0", previewStability.name);
      await waitFor(() => expect(screen.getByRole("button", { name: "Open “" + previewStability.name + "”" })).toBeTruthy());
      await waitFor(() => expect(thumbnail.mock.calls.length).toBeGreaterThanOrEqual(2));
      await act(async () => { await Promise.all(thumbnail.mock.results.map(result => result.value)); });
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select case when ? = ? then 1 else 2 end as urls").get(previewStability.svg, previewStability.svg) as { urls: number };
      expect(oracle.urls).toBe(previewStability.urls);
      expect(createObjectURL).toHaveBeenCalledTimes(previewStability.urls);
      expect(revokeObjectURL).not.toHaveBeenCalled();
      expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:stable");
    } finally { view.unmount(); store.close(); }
  });

  it("retries failed visible thumbnails without disturbing other rows", async () => {
    const entries = [thumbnailRetry.id, thumbnailRetry.other].map((id, index) => ({ id, name: `Drawing ${index}`, schema: "drawing", createdAt: 1, changedAt: 1, deleted: false }));
    const callbacks = new Set<Element>(), listeners = new Set<(change: {id:string;revision:number|null}) => void>();
    let deliver: IntersectionObserverCallback = () => {};
    vi.stubGlobal("IntersectionObserver", function (callback: IntersectionObserverCallback) { deliver = callback; return { observe: (element:Element) => callbacks.add(element), unobserve: (element:Element) => callbacks.delete(element), disconnect() {} }; });
    let failures = thumbnailRetry.initialFailures, url = 0;
    const thumbnail = vi.fn(async (id:string) => {
      if (id === thumbnailRetry.id && failures > 0) { failures--; throw Error("transient read"); }
      return { bytes: new TextEncoder().encode(thumbnailRetry.svg), revision: 1 };
    });
    const library = { list: async (options?:{deleted?:boolean}) => options?.deleted ? [] : entries, thumbnail, subscribe: (listener:(change:{id:string;revision:number|null})=>void) => { listeners.add(listener); return () => listeners.delete(listener); } } as unknown as DocumentLibraryPropsV1["library"];
    const createObjectURL = vi.fn(() => `blob:retry/${++url}`), revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = revokeObjectURL; });
    const { view } = mount(library);
    const enter = (id:string, isIntersecting:boolean) => {
      const target = document.querySelector(`[data-semio-document-id="${id}"]`)!;
      expect(callbacks.has(target)).toBe(true);
      act(() => deliver([{target,isIntersecting} as IntersectionObserverEntry], {} as IntersectionObserver));
    };
    const reads = (id:string) => thumbnail.mock.calls.filter(([seen]) => seen === id).length;
    try {
      await findByRole("button", { name: "Open “Drawing 1”" });
      enter(thumbnailRetry.id, true); enter(thumbnailRetry.other, true);
      await act(async () => { await new Promise(resolve => setTimeout(resolve, thumbnailRetry.delayMs * thumbnailRetry.attempts + 50)); });
      await waitFor(() => expect(reads(thumbnailRetry.id)).toBe(thumbnailRetry.attempts));
      await waitFor(() => expect(document.querySelector(`[data-semio-document-id="${thumbnailRetry.id}"] img`)).not.toBeNull());
      expect(reads(thumbnailRetry.other)).toBe(1);
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select ? + 1 as attempts").get(thumbnailRetry.initialFailures) as {attempts:number};
      expect(reads(thumbnailRetry.id)).toBe(oracle.attempts);
      const before = document.querySelector(`[data-semio-document-id="${thumbnailRetry.id}"] img`)!.getAttribute("src");
      failures = 1; act(() => { for (const listener of listeners) listener({id:thumbnailRetry.id,revision:null}); });
      await waitFor(() => expect(reads(thumbnailRetry.id)).toBe(thumbnailRetry.attempts + 1));
      expect(document.querySelector(`[data-semio-document-id="${thumbnailRetry.id}"] img`)?.getAttribute("src")).toBe(before);
      await act(async () => { await new Promise(resolve => setTimeout(resolve, thumbnailRetry.delayMs + 50)); });
      await waitFor(() => expect(reads(thumbnailRetry.id)).toBe(thumbnailRetry.attempts + 2));
      expect(document.querySelector(`[data-semio-document-id="${thumbnailRetry.id}"] img`)?.getAttribute("src")).toBe(before);
      failures = 99; act(() => { for (const listener of listeners) listener({id:thumbnailRetry.id,revision:null}); });
      await waitFor(() => expect(reads(thumbnailRetry.id)).toBe(thumbnailRetry.attempts + 3));
      enter(thumbnailRetry.id, false);
      const count = reads(thumbnailRetry.id);
      await new Promise(resolve => setTimeout(resolve, thumbnailRetry.delayMs * thumbnailRetry.attempts + 100));
      expect(reads(thumbnailRetry.id)).toBe(count);
      expect(revokeObjectURL).toHaveBeenCalledWith(before);
      expect(reads(thumbnailRetry.other)).toBe(1);
      enter(thumbnailRetry.id, true);
      await act(async () => { await new Promise(resolve => setTimeout(resolve, thumbnailRetry.delayMs * thumbnailRetry.attempts + 50)); });
      expect(reads(thumbnailRetry.id)).toBe(count + thumbnailRetry.attempts);
      await act(async () => { await new Promise(resolve => setTimeout(resolve, thumbnailRetry.delayMs * thumbnailRetry.attempts + 50)); });
      expect(reads(thumbnailRetry.id)).toBe(count + thumbnailRetry.attempts);
      expect(reads(thumbnailRetry.other)).toBe(1);
    } finally { view.unmount(); }
  });

  it("retries a newer head after a failed thumbnail read", async () => {
    const id = "newer-preview", entry = { id, name: "Drawing", schema: "drawing", createdAt: 1, changedAt: 1, deleted: false };
    const listeners = new Set<(change: {id:string;revision:number|null}) => void>();
    let next = false, calls = 0;
    const thumbnail = vi.fn(async () => { if (!next) return {bytes:new TextEncoder().encode(previewHead.before),revision:1}; if (++calls === 1) throw Error("transient read"); return {bytes:new TextEncoder().encode(previewHead.after),revision:2}; });
    const library = { list: async (options?:{deleted?:boolean}) => options?.deleted ? [] : [entry], thumbnail, subscribe: (listener:(change:{id:string;revision:number|null})=>void) => {listeners.add(listener);return () => listeners.delete(listener);} } as unknown as DocumentLibraryPropsV1["library"];
    let count = 0; const revoked = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = () => `blob:new-head/${++count}`; static revokeObjectURL = revoked; });
    const {view} = mount(library);
    try {
      await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:new-head/1"));
      next = true; act(() => {for (const listener of listeners) listener({id,revision:2});});
      expect(document.querySelector('[data-semio-document-thumbnail] img')).toBeNull();
      expect(revoked).toHaveBeenCalledWith("blob:new-head/1");
      await waitFor(() => expect(document.querySelector('[data-semio-document-thumbnail] img')?.getAttribute("src")).toBe("blob:new-head/2"));
      expect(calls).toBe(2);
    } finally {view.unmount();vi.unstubAllGlobals();}
  });

  it("only reloads the document whose preview was published", async () => {
    const channel = `document-library-test-${crypto.randomUUID()}`;
    const { library, records, store } = await seeded(corpus.documents, new BroadcastChannel(channel));
    const writer = await createBrowserStoreV1(records, { channel: new BroadcastChannel(channel) });
    const { document: id, olderSvg, svg } = corpus.thumbnailUpdate;
    const artwork = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
    expect(artwork.localName).toBe("svg");
    const createObjectURL = vi.fn(() => "blob:document-library/thumbnail");
    const revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", class extends URL {
      static createObjectURL = createObjectURL;
      static revokeObjectURL = revokeObjectURL;
    });
    const older = Promise.withResolvers<{bytes:Uint8Array;revision:number}>();
    let firstTargetRead = true;
    const thumbnail = vi.fn((documentId: string) => {
      if (documentId === id && firstTargetRead) {
        firstTargetRead = false;
        return older.promise;
      }
      return library.thumbnail(documentId);
    });
    const { view } = mount({ ...library, thumbnail });
    try {
      await waitFor(() => expect(thumbnail).toHaveBeenCalledTimes(corpus.documents));
      thumbnail.mockClear();
      const saved = await writer.savedSnapshot(id);
      expect(await writer.setThumbnailForHead(id, saved!.head, new TextEncoder().encode(svg))).toBe(true);
      const row = `[data-semio-document-id="${id}"]`;
      await waitFor(() => expect(document.querySelector(`${row} img`)?.getAttribute("src")).toBe("blob:document-library/thumbnail"));
      older.resolve({bytes:new TextEncoder().encode(olderSvg),revision:1});
      await older.promise;
      expect(thumbnail.mock.calls.map(([id]) => id)).toEqual([id]);
      expect(createObjectURL).toHaveBeenCalledTimes(1);
    } finally {
      view.unmount();
      writer.close();
      store.close();
    }
    expect(revokeObjectURL.mock.calls).toEqual([["blob:document-library/thumbnail"]]);
  });

  it.each(removeFocus)("preserves focus movement during delayed removal: moved=$moved", async ({moved, focus}) => {
    const {library,store} = await seeded(1), gate = Promise.withResolvers<void>();
    const outside = document.createElement("button"); outside.textContent = "outside"; document.body.append(outside);
    const protect = async (_id:string, task:()=>Promise<void>) => { await gate.promise; await task(); return "done" as const; };
    const {view} = mount(library, {protect});
    try {
      const remove = await findByRole("button", {name:"Delete “Drawing 0”"});
      remove.focus(); fireEvent.click(remove);
      await findByText(/Working…/);
      if (moved) outside.focus();
      await act(async () => { gate.resolve(); });
      const undo = await findByRole("button", {name:"Undo"});
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select case when ? then 'outside' else 'undo' end as focus").get(Number(moved)) as {focus:string};
      expect(oracle.focus).toBe(focus);
      expect(document.activeElement).toBe(moved ? outside : undo);
    } finally { gate.resolve(); view.unmount(); outside.remove(); store.close(); }
  });

  it.each(trashCollapseConfirmation)("clears a hidden purge confirmation on trash collapse: $action", async ({action, closeCalls, dialog}) => {
    const {library,store} = await seeded(1), close = vi.fn();
    await library.remove("id-0");
    const {view} = mount(library, {onClose:close});
    try {
      const trash = await findByRole("button", {name:"Deleted documents (1)"});
      fireEvent.click(trash);
      fireEvent.click(await findByRole("button", {name:"Delete “Drawing 0” forever"}));
      expect(screen.getByRole("alertdialog")).toBeTruthy();
      trash.focus(); fireEvent.click(trash);
      expect(screen.queryByRole("alertdialog")).toBeNull();
      if (action === "escape") fireEvent.keyDown(trash, {key:"Escape"});
      else fireEvent.click(trash);
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select case when ? = 'escape' then 1 else 0 end as calls, 0 as dialog").get(action) as {calls:number;dialog:number};
      expect([oracle.calls, Boolean(oracle.dialog)]).toEqual([closeCalls, dialog]);
      expect(close).toHaveBeenCalledTimes(closeCalls);
      expect(screen.queryByRole("alertdialog") !== null).toBe(dialog);
      if (action === "reopen") expect(await findByRole("button", {name:"Delete “Drawing 0” forever"})).toBeTruthy();
    } finally { view.unmount(); store.close(); }
  });

  it("completes removal and purge through the actual tab protection contract", async () => {
    const { library, store } = await seeded(1), active = new Set<string>();
    const locks = { request: async (name: string, _options: LockOptions, run: (lock: Lock | null) => Promise<unknown>) => { if (active.has(name)) return run(null); active.add(name); try { return await run({ name, mode: "exclusive" }); } finally { active.delete(name); } }, query: async () => ({}) };
    const channel = { postMessage() {}, addEventListener() {}, close() {} };
    const tab = createBrowserTabV1({ store, locks: locks as never, channel, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
    const protect = vi.fn(tab.protect);
    mount(library, { protect });
    fireEvent.click(await findByRole("button", { name: "Delete “" + protectedRemovePurge.name + "”" }));
    await findByRole("button", { name: "Undo" });
    expect(await protect.mock.results[0]!.value).toBe(protectedRemovePurge.protectResult);
    expect(screen.queryByRole("alert")).toBeNull();
    fireEvent.click(await findByRole("button", { name: "Deleted documents (1)" }));
    fireEvent.click(button("Delete “" + protectedRemovePurge.name + "” forever"));
    const confirm = screen.getByRole("alertdialog").querySelector<HTMLButtonElement>("button")!;
    fireEvent.click(confirm);
    await waitFor(() => expect(protect).toHaveBeenCalledTimes(2));
    expect(await protect.mock.results[1]!.value).toBe(protectedRemovePurge.protectResult);
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(screen.queryByRole("alert")).toBeNull();
    using sqlite = new DatabaseSync(":memory:");
    const oracle = sqlite.prepare("select 0 as kept, 0 as deleted").get() as { kept:number;deleted:number };
    expect([oracle.kept, oracle.deleted]).toEqual([protectedRemovePurge.keptAfterPurge, protectedRemovePurge.deletedAfterPurge]);
    expect([await library.list(), await library.list({ deleted: true })]).toEqual([[], []]);
    store.close();
  });

  it.each(libraryLocale)("renders document dates using the accepted $locale tag", async ({ locale, heading }) => {
    const { library, store } = await seeded(1), entry = (await library.list())[0]!;
    const { view } = mount(library, { locale });
    try {
      await findByRole("heading", { name: heading });
      const time = view.container.querySelector("time")!;
      expect(time).toBeTruthy();
      const formatted = new Intl.DateTimeFormat(locale.replaceAll("_", "-"), { dateStyle: "medium", timeStyle: "short" }).format(entry.changedAt);
      expect(time.textContent).toContain(formatted);
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select ? as timestamp").get(entry.changedAt) as { timestamp: number };
      expect(time.getAttribute("datetime")).toBe(new Date(oracle.timestamp).toISOString());
    } finally { view.unmount(); store.close(); }
  });

  it("disables trash mutations while another library operation is pending", async () => {
    const { library, store } = await seeded(3), prepared = Promise.withResolvers<void>();
    await library.remove("id-1");
    const file = vi.fn(async (id: string, present: undefined, signal: AbortSignal) => { const bytes = await library.file(id, present, signal); await prepared.promise; return bytes; });
    const { view } = mount({ ...library, file }, { files: { save: fileSave(), open: vi.fn(async () => null) } });
    try {
      fireEvent.click(await findByRole("button", { name: "Delete “Drawing 0”" }));
      await findByRole("button", { name: "Undo" });
      fireEvent.click(await findByRole("button", { name: "Deleted documents (2)" }));
      fireEvent.click(button("Delete “Drawing 1” forever"));
      expect(screen.getByRole("alertdialog")).toBeTruthy();
      fireEvent.click(button("Save “Drawing 2” as a file"));
      await findByRole("button", { name: "Cancel" });
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select ? > 0 as disabled").get(1) as { disabled: number };
      expect(Boolean(oracle.disabled)).toBe(busyTrashActions.expectedDisabled);
      for (const key of busyTrashActions.keys) expect((view.container.querySelector('[data-semio-focus="' + key + '"]') as HTMLButtonElement).disabled).toBe(busyTrashActions.expectedDisabled);
      await act(async () => { prepared.resolve(); });
      await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
      for (const key of busyTrashActions.keys) expect((view.container.querySelector('[data-semio-focus="' + key + '"]') as HTMLButtonElement).disabled).toBe(false);
      fireEvent.click(button("Undo"));
      await findByRole("button", { name: "Open “Drawing 0”" });
      expect((await library.list()).some(row => row.id === "id-0")).toBe(true);
    } finally { prepared.resolve(); view.unmount(); store.close(); }
  });

  it.each(externalUndo)("reconciles undo when another actor changes $id: $operation", async ({ operation, id, remains }) => {
    const { library, store } = await seeded(2);
    await library.remove("id-1");
    const { view } = mount(library);
    try {
      fireEvent.click(await findByRole("button", { name: "Delete “Drawing 0”" }));
      await findByRole("button", { name: "Undo" });
      await act(async () => { if (operation === "restore") await library.restore(id); else await library.purge(id); });
      if (operation === "restore") await findByRole("button", { name: `Open “Drawing ${id === "id-0" ? 0 : 1}”` });
      else await waitFor(() => expect(screen.queryByText("Deleted documents (2)")).toBeNull());
      using sqlite = new DatabaseSync(":memory:");
      const oracle = sqlite.prepare("select ? <> ? as remains").get(id, "id-0") as { remains: number };
      expect(Boolean(oracle.remains)).toBe(remains);
      await waitFor(() => expect(screen.queryByRole("button", { name: "Undo" }) !== null).toBe(remains));
    } finally { view.unmount(); store.close(); }
  });

  it.each(trashUndo)("keeps undo only when restoring a different document: $restore", async ({ restore, remains }) => {
    const { library } = await seeded(2);
    await library.remove("id-1");
    mount(library);
    fireEvent.click(await findByRole("button", { name: "Delete “Drawing 0”" }));
    await findByRole("button", { name: "Undo" });
    fireEvent.click(await findByRole("button", { name: "Deleted documents (2)" }));
    fireEvent.click(button("Restore “" + restore + "”"));
    await findByRole("button", { name: "Open “" + restore + "”" });
    using sqlite = new DatabaseSync(":memory:");
    const oracle = sqlite.prepare("select ? <> ? as remains").get(restore, "Drawing 0") as { remains: number };
    expect(Boolean(oracle.remains)).toBe(remains);
    expect(screen.queryByRole("button", { name: "Undo" }) !== null).toBe(remains);
    if (remains) {
      fireEvent.click(button("Undo"));
      await findByRole("button", { name: "Open “Drawing 0”" });
      expect((await library.list()).map(row => row.id).sort()).toEqual(["id-0", "id-1"]);
    }
  });

  it.each(["en", "de"] as const)("deletes with undo in %s", async (locale) => {
    const words = corpus.words[locale];
    mount((await seeded(3)).library, { locale });
    expect(await findByRole("heading", { name: words.title })).toBeTruthy();
    fireEvent.click(await findByRole("button", { name: words.delete }));
    await waitFor(() => expect(document.activeElement?.textContent).toBe(words.undo));
    expect(screen.getByText(words.deleted, { exact: false })).toBeTruthy();
    expect(screen.queryByRole("button", { name: words.delete })).toBeNull();
    fireEvent.click(button(words.undo));
    expect(await findByRole("button", { name: words.delete })).toBeTruthy();
  });

  it("retains an in-progress rename while another operation is busy", async () => {
    const { library } = await seeded(1), pending = Promise.withResolvers<boolean>();
    mount(library, { files: { save: fileSave(() => pending.promise), open: vi.fn(async () => null) } });
    fireEvent.click(await findByRole("button", { name: "Rename “Drawing 0”" }));
    fireEvent.change(screen.getByRole("textbox", { name: "Name" }), { target: { value: busyRename.name } });
    fireEvent.click(button("Save “Drawing 0” as a file"));
    await waitFor(() => expect(document.querySelector('[data-semio-focus="cancel"]')).not.toBeNull());
    const rename = button("Rename “Drawing 0”"), apply = button("Apply name");
    expect((rename as HTMLButtonElement).disabled).toBe(true);
    fireEvent.keyDown(rename, { key: "F2" });
    expect((screen.getByRole("textbox", { name: "Name" }) as HTMLInputElement).value).toBe(busyRename.name);
    fireEvent.click(apply);
    expect((screen.getByRole("textbox", { name: "Name" }) as HTMLInputElement).value).toBe(busyRename.name);
    expect((apply as HTMLButtonElement).disabled).toBe(true);
    act(() => { apply.closest("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })); });
    expect((screen.getByRole("textbox", { name: "Name" }) as HTMLInputElement).value).toBe(busyRename.name);
    expect((await library.list())[0]?.name).toBe(busyRename.before);
    await act(async () => { pending.resolve(true); });
    await waitFor(() => expect(document.querySelector('[data-semio-focus="cancel"]')).toBeNull());
    fireEvent.click(button("Apply name"));
    await findByRole("button", { name: `Open “${busyRename.name}”` });
    using sqlite = new DatabaseSync(":memory:");
    sqlite.exec("create table document (name text); insert into document values ('Drawing 0')");
    sqlite.prepare("update document set name = ?").run(busyRename.name);
    const expected = sqlite.prepare("select name from document").get() as {name: string};
    expect((await library.list())[0]?.name).toBe(expected.name);
  });

  it.each([false, true])("returns focus after delayed rename without overriding later movement: moved=%s", async (moved) => {
    expect(new Ajv().validate(renameFocusSchema, renameFocus)).toBe(true);
    const pending = Promise.withResolvers<void>(); let name = "Drawing 0";
    const rename = vi.fn(async (_id: string, value: string) => { await pending.promise; name = value; });
    const library = { list: async (options?: { deleted?: boolean }) => options?.deleted ? [] : [{ id: "id-0", name, changedAt: 1000000 }], subscribe: () => () => {}, thumbnail: async () => null, rename } as unknown as DocumentLibraryPropsV1["library"];
    const outside = document.createElement("button"); outside.textContent = renameFocus.outside; document.body.append(outside);
    try {
      mount(library);
      const row = await findByRole("button", { name: "Open “Drawing 0”" }); row.focus(); fireEvent.keyDown(row, { key: "F2" });
      const input = screen.getByRole("textbox", { name: "Name" }); expect(document.activeElement).toBe(input);
      fireEvent.change(input, { target: { value: renameFocus.name } }); act(() => { input.closest("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })); });
      await findByText(/Working…/); if (moved) outside.focus();
      await act(async () => { pending.resolve(); });
      const result = await findByRole("button", { name: `Rename “${renameFocus.name}”` });
      await waitFor(() => expect(document.activeElement).toBe(moved ? outside : result));
      using sqlite = new DatabaseSync(":memory:");
      const expected = sqlite.prepare("select case when ? then ? else ? end as focus").get(Number(moved), renameFocus.outside, renameFocus.expectedFocus) as { focus: string };
      expect(moved ? document.activeElement?.textContent : (document.activeElement as HTMLElement).dataset.semioFocus).toBe(expected.focus);
    } finally { outside.remove(); }
  });

  it("renames with F2, keeps the old name on Escape, and duplicates", async () => {
    mount((await seeded(1)).library);
    const row = await findByRole("button", { name: "Open “Drawing 0”" });
    fireEvent.keyDown(row, { key: "F2" });
    fireEvent.change(screen.getByRole("textbox", { name: "Name" }), { target: { value: "discarded" } });
    fireEvent.keyDown(screen.getByRole("textbox"), { key: "Escape" });
    fireEvent.click(button("Rename “Drawing 0”"));
    fireEvent.change(screen.getByRole("textbox"), { target: { value: "House" } });
    fireEvent.click(button("Apply name"));
    fireEvent.click(await findByRole("button", { name: "Duplicate “House”" }));
    expect(await findByRole("button", { name: "Open “House (copy)”" })).toBeTruthy();
  });

  it("removes forever only after a confirmation that starts on keeping", async () => {
    const { library } = await seeded(1);
    await library.remove("id-0");
    mount(library);
    fireEvent.click(await findByRole("button", { name: "Deleted documents (1)" }));
    fireEvent.click(button("Delete “Drawing 0” forever"));
    expect(document.activeElement).toBe(button("Keep"));
    fireEvent.click(within(screen.getByRole("alertdialog"), "Delete forever"));
    await waitFor(async () => expect(await library.list({ deleted: true })).toEqual([]));
  });

  it("saves a file, opens the chosen file, and follows the library by itself", async () => {
    const { library } = await seeded(1);
    const saved: Uint8Array[] = [];
    const { props } = mount(library, { files: { save: fileSave(async (_name, bytes) => { saved.push(bytes); return true; }), open: vi.fn(async () => (saved[0] ? { name: "Drawing 0", bytes: saved[0] } : null)) } });
    fireEvent.click(await findByRole("button", { name: "Save “Drawing 0” as a file" }));
    await waitFor(() => expect(saved).toHaveLength(1));
    fireEvent.click(button("Open file"));
    await waitFor(() => expect(props.open).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Open “Drawing 0”" })).toHaveLength(2));
    await library.create("elsewhere", "drawing");
    expect(await findByRole("button", { name: "Open “elsewhere”" })).toBeTruthy();
  });

  it("says a failure in words with saving as a file as the way out", async () => {
    const { props } = mount((await seeded(1)).library, { open: async () => { throw new Error("refused"); } });
    fireEvent.click(await findByRole("button", { name: "Open “Drawing 0”" }));
    const alert = await findByRole("alert");
    expect(alert.textContent).toContain("could not be opened");
    fireEvent.click(within(alert, "Save “Drawing 0” as a file"));
    await waitFor(() => expect(props.files!.save).toHaveBeenCalled());
  });

  it("closes on Escape only when closing is offered, and a menu command runs once", async () => {
    const onClose = vi.fn();
    const { props } = mount((await seeded(1)).library, { onClose, command: { kind: "create", serial: 1 } });
    await waitFor(() => expect(props.create).toHaveBeenCalledTimes(1));
    fireEvent.keyDown(screen.getByRole("heading"), { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});

describe("opening through the shell path", () => {
  const port = (store: BrowserStoreV1, log: string[], attached = true): BrowserDocumentOpeningPortV1 => ({
    store,
    writeInitial: (id, archive, schema) => withActiveBrowserCustodyV1(store, custodyLocks, id, (scope) => store.write(id, archive, null, { schema, custody: scope.custody })),
    start: async (schema) => ({
      load: async (bytes, _signal, revision) => { log.push(`load ${new TextDecoder().decode(bytes)} revision ${revision}`); },
      archive: async () => new TextEncoder().encode("empty"),
      identity: async () => "program-document",
      attach: async (documentId, key) => { log.push(`attach ${schema} ${documentId} ${key}`); return attached; },
      publish: async (name) => { log.push(`publish ${name}`); return true; },
      discard: async () => { log.push("discard"); },
    }),
  });
  const signal = new AbortController().signal;

  it("loads the stored bytes, then attaches under the program's identity and the library key", async () => {
    const { store } = await seeded(1), log: string[] = [];
    await openBrowserDocumentV1(port(store, log), { id: "id-0", name: "Drawing 0", schema: "drawing" }, signal);
    expect(log).toEqual(["load bytes 0 revision 1", "attach drawing program-document id-0", "publish Drawing 0"]);
  });

  it("keeps a new document's empty archive before it is attached", async () => {
    const { store, library } = await seeded(0), log: string[] = [];
    const id = await createBrowserDocumentV1(port(store, log), library, "drawing", signal);
    expect(new TextDecoder().decode((await store.read(id))!.bytes)).toBe("empty");
    expect(log).toEqual(["attach drawing program-document id-0", "publish "]);
  });

  it("leaves neither program nor entry behind when attaching is refused", async () => {
    const { store, library } = await seeded(0), log: string[] = [];
    await expect(createBrowserDocumentV1(port(store, log, false), library, "drawing", signal)).rejects.toThrow("attachment-refused");
    expect(log.at(-1)).toBe("discard");
    expect([await library.list(), await library.list({ deleted: true })]).toEqual([[], []]);
  });
});

describe("a tab that only shows the document, while the other one edits", () => {
  it.each(viewerRevisions)("follows $name", async (row) => {
    const oracle = new DatabaseSync(":memory:");
    oracle.exec("CREATE TABLE revisions (revision INTEGER NOT NULL)");
    oracle.prepare("INSERT INTO revisions VALUES (?)").run(row.head);
    let listener!: (change: Readonly<{ id: string; revision: number | null }>) => void, pending: (() => void) | null = null, shown = 0, release!: (revision: number | null) => void;
    const head = new Promise<number | null>((resolve) => { release = resolve; });
    const stop = followNewerV1({ id: "a", opened: row.opened, subscribe: (heard) => { listener = heard; return () => {}; }, head: () => { expect(listener).toBeTypeOf("function"); return head; }, show: () => { shown += 1; }, quiet: 1_500, delay: (run) => { pending = run; return () => { pending = null; }; } });
    listener({ id: "b", revision: 99 });
    listener({ id: "a", revision: null });
    for (const revision of row.events) listener({ id: "a", revision });
    if (row.stopped) stop();
    release((oracle.prepare("SELECT max(revision) AS revision FROM revisions").get() as { revision: number }).revision);
    await Promise.resolve();
    if (pending !== null) (pending as () => void)();
    expect(shown).toBe(row.shown);
    stop();
    oracle.close();
  });
});
