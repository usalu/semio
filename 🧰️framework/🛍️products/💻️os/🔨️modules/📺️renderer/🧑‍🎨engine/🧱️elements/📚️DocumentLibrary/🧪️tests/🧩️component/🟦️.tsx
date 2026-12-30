/** 🧪️ `📚️DocumentLibrary` over the library on the memory record store: listing, keyboard, undo, final removal, files, failures, and the shell-path opening sequence. */
import { cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { Blob as PlatformBlob } from "node:buffer";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DocumentLibraryV1, type DocumentLibraryPropsV1 } from "../../🟦️.tsx";
import { createBrowserDocumentV1, openBrowserDocumentV1, type BrowserDocumentOpeningPortV1 } from "../../🚪️opening/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1, type BrowserStoreChannelV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserTabV1, documentsHeldElsewhereV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json" with { type: "json" };

beforeEach(() => { vi.stubGlobal("Blob", PlatformBlob); });
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({}) };
const seeded = async (count: number, channel?: BrowserStoreChannelV1) => {
  let at = 1_000_000, next = 0;
  const records = memoryRecordStoreV1();
  const store = await createBrowserStoreV1(records, { now: () => at--, ...(channel === undefined ? {} : { channel }) });
  const library = browserLibraryV1(store, blobs, () => `id-${next++}`);
  for (let number = 0; number < count; number++) {
    const id = await library.create(corpus.name.replace("{number}", String(number)), "drawing");
    await store.write(id, new TextEncoder().encode(`bytes ${number}`), null);
  }
  return { store, library, records };
};
const mount = (library: DocumentLibraryPropsV1["library"], more: Partial<DocumentLibraryPropsV1> = {}) => {
  const props: DocumentLibraryPropsV1 = { library, locale: "en", activeId: null, open: vi.fn(async () => {}), create: vi.fn(async () => {}), openArchive: vi.fn(async () => {}), files: { save: vi.fn(async () => true), open: vi.fn(async () => null) }, ...more };
  return { props, view: render(<DocumentLibraryV1 {...props} />) };
};
const within = (area: Element, label: string) => [...area.querySelectorAll("button")].find((found) => found.textContent === label || found.getAttribute("aria-label") === label)!;
const button = (name: string) => screen.getByRole("button", { name });
const shown = async <T,>(find: () => T): Promise<T> => { await waitFor(() => void find()); return find(); };
const findByRole = (role: string, options?: { name: string }) => shown(() => screen.getByRole(role, options));
const findByText = (matcher: RegExp) => shown(() => screen.getByText(matcher));

describe("DocumentLibraryV1", () => {
  it("hands a document archive to the shell's import instead of calling it damaged", async () => {
    const { library } = await seeded(1), bytes = new TextEncoder().encode(corpus.archiveFile.magic);
    const { props } = mount(library, { files: { save: vi.fn(async () => true), open: vi.fn(async () => ({ name: corpus.archiveFile.name, bytes })) } });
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
    const first = createBrowserTabV1({ store, locks: locksOf("tab-a") as never, channel: new BroadcastChannel(`handover-${crypto.randomUUID()}`), hooks: { handOver: async () => true, handedOver: () => {}, lost: () => {} } });
    await first.claim("id-0");
    const remove = vi.fn(library.remove);
    mount({ ...library, remove }, { heldElsewhere: () => documentsHeldElsewhereV1(locksOf("tab-b") as never) });
    await findByText(/Open in another tab/u);
    fireEvent.click(await findByRole("button", { name: "Delete “Drawing 0”" }));
    expect((await findByRole("alert")).textContent).toMatch(/is open in another tab/u);
    expect(remove).not.toHaveBeenCalled();
    first.release("id-0");
    await waitFor(() => expect(screen.queryByText("Working…")).toBeNull());
    fireEvent.click(button("Delete “Drawing 0”"));
    await waitFor(() => expect(remove).toHaveBeenCalledWith("id-0"));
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
    const older = Promise.withResolvers<Uint8Array>();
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
      older.resolve(new TextEncoder().encode(olderSvg));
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
    const { props } = mount(library, { files: { save: vi.fn(async (_name, bytes) => { saved.push(bytes); return true; }), open: vi.fn(async () => (saved[0] ? { bytes: saved[0] } : null)) } });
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
  const port = (store: BrowserDocumentOpeningPortV1["store"], log: string[], attached = true): BrowserDocumentOpeningPortV1 => ({
    store,
    start: async (schema) => ({
      load: async (bytes) => { log.push(`load ${new TextDecoder().decode(bytes)}`); },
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
    expect(log).toEqual(["load bytes 0", "attach drawing program-document id-0", "publish Drawing 0"]);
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
