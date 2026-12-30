/** 👯️ LAW: copies of one drawing carry one document id and stay drawings of their own: opening one from the list shows exactly that entry, never makes another, and leaves its twin as it was. */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { browserLibraryV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { abandonProgramContentV1, programContentAbandonedV1 } from "../../../../🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import { documentsForShellV1, type ShellDocumentHostV1 } from "../../../🪝️shell/🟦️.tsx";
import { createBrowserDocumentWritersV1 } from "../../../🗄️browser-documents/🎟️writers/🟦️.ts";

const records = vi.hoisted(() => ({ current: undefined as unknown }));
vi.mock("../../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts", () => ({ openIndexedRecordStoreV1: async () => records.current }));

type Drawing = Readonly<{ id: string; name: string; count: number }>;
const archiveOf = (drawing: Drawing) => ({ parent_pack: Array.from(new TextEncoder().encode(JSON.stringify(drawing))), parent_spr: [1], members: [] });
const drawingOf = (archive: { parent_pack: ArrayLike<number> }): Drawing => JSON.parse(new TextDecoder().decode(Uint8Array.from(archive.parent_pack)));
const stored = (bytes: Uint8Array): Drawing => drawingOf(decodeDocumentArchiveBytes(bytes));

afterEach(() => { cleanup(); vi.unstubAllGlobals(); localStorage.clear(); });

async function page() {
  vi.stubGlobal("indexedDB", new IndexedDbDouble().factory);
  const memory = memoryRecordStoreV1();
  records.current = memory;
  const store = await createBrowserStoreV1(memory), library = browserLibraryV1(store, { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => {} });
  const programs = new Map<number, Drawing>();
  const sessions = new Map<string, Readonly<{ instanceId: number; clientInstanceId: string; binding: never }>>();
  let instances = 0, shownInstance = 0, clients = 0;
  const faults = { load: 0, attach: 0, close: 0 };
  const failing = (step: keyof typeof faults): boolean => (faults[step] > 0 ? (faults[step]--, true) : false);
  const handle = {
    pluginId: "s.law",
    createApp: async () => { const id = ++instances; programs.set(id, { id: `born-${id}`, name: "", count: 0 }); return id; },
    destroyApp: async (id: number) => { programs.delete(id); },
    loadAppDocumentArchive: async (id: number, archive: ReturnType<typeof decodeDocumentArchiveBytes>) => { if (failing("load")) throw new Error("law.load"); programs.set(id, drawingOf(archive)); },
    readAppDocumentArchive: async (id: number) => archiveOf(programs.get(id)!),
    readAppDocumentIdentity: async (id: number) => ({ parent_document_id: programs.get(id)!.id }),
    readHistory: async () => ({ editCount: 1, upserts: [] }),
  };
  const app = { id: "s.law.drawing@1/core#editor", role: "editor", io: { artifactSchema: "law.drawing", ports: [] } };
  const shell = documentsForShellV1({});
  const host = {
    programs: () => [{ handle, app }],
    primaryApp: () => app,
    instance: () => shownInstance,
    activeKey: () => null,
    quiesce: async () => true,
    attach: async (_handle: unknown, _app: unknown, instanceId: number, documentId: string, _key: string, binding: never) => {
      if (failing("attach")) return null;
      const clientInstanceId = `client-${++clients}`;
      sessions.set(documentId, { instanceId, clientInstanceId, binding });
      return { runtimeKey: documentId, clientInstanceId };
    },
    close: (receipt: { runtimeKey: string; clientInstanceId: string }) => {
      const held = sessions.get(receipt.runtimeKey);
      if (held?.clientInstanceId !== receipt.clientInstanceId) return;
      if (failing("close")) throw new Error("law.close");
      sessions.delete(receipt.runtimeKey);
      void shell.releaseBrowserDocumentBindingV1(held.binding);
    },
    currentProgram: () => true,
    destroy: async (_handle: unknown, instanceId: number) => { programs.delete(instanceId); },
    publish: async (_handle: unknown, _app: unknown, instanceId: number) => {
      const previous = shownInstance;
      shownInstance = instanceId;
      if (previous === 0 || previous === instanceId || programContentAbandonedV1(handle, previous) || [...sessions.values()].some((session) => session.instanceId === previous)) return true;
      await shell.keepImportedProgramV1(handle as never, app as never, previous, "", new AbortController().signal, undefined, async () => true);
      shownInstance = instanceId;
      return true;
    },
    transfer: async (_name: string, signal: AbortSignal, run: (task: { signal: AbortSignal; progress(): void }) => Promise<void>) => run({ signal, progress: () => {} }),
    importArchive: async () => false,
    notify: () => {},
  } as unknown as ShellDocumentHostV1;
  const first = await library.create("Alpha", "law.drawing");
  await store.write(first, encodeDocumentArchiveBytes(archiveOf({ id: "doc-1", name: "Alpha", count: 12 }) as never), null, { schema: "law.drawing" });
  shell.documentLibraryViewV1.bind(host);
  const started = await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
  shownInstance = started!.instanceId;
  shell.documentLibraryViewV1.bind(host);
  await waitFor(() => expect(shell.documentLibraryViewV1.snapshot().activeId).toBe(first));
  const edit = async (change: Partial<Drawing>) => {
    const next = { ...programs.get(shownInstance)!, ...change };
    programs.set(shownInstance, next);
    const key = shell.documentLibraryViewV1.snapshot().activeId!;
    await store.write(key, encodeDocumentArchiveBytes(archiveOf(next) as never), (await store.read(key))!.revision);
  };
  const open = async (key: string, name: string) => {
    shell.documentLibraryViewV1.show();
    cleanup();
    render(createElement(shell.ShellDocumentLibraryV1, { locale: "en" }));
    fireEvent.click(await screen.findByRole("button", { name: `Open “${name}”` }));
    await waitFor(() => expect(shell.documentLibraryViewV1.snapshot().activeId).toBe(key), { timeout: 4_000 });
  };
  const listed = async () => (await library.list()).length;
  const press = async (name: string) => {
    shell.documentLibraryViewV1.show();
    cleanup();
    render(createElement(shell.ShellDocumentLibraryV1, { locale: "en" }));
    fireEvent.click(await screen.findByRole("button", { name: `Open “${name}”` }));
  };
  const attached = () => [...sessions.values()].filter((session) => session.instanceId === shownInstance).map((session) => (session.binding as { key: string }).key);
  return { first, library, edit, open, listed, press, attached, faults, shell, screen: () => programs.get(shownInstance)!, saved: async (key: string) => stored((await store.read(key))!.bytes) };
}

describe("two entries that carry one document id", () => {
  it("opens the original after its copy was edited, and the copy after the original was edited, each unchanged and no entry more", async () => {
    const at = await page();
    const copy = await at.library.duplicate(at.first, "Alpha copy");
    await at.open(copy, "Alpha copy");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    await at.edit({ name: "Copy edited", count: 13 });
    await at.open(at.first, "Alpha");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    expect(await at.listed()).toBe(2);
    await at.edit({ count: 14 });
    await at.open(copy, "Alpha copy");
    expect(at.screen()).toEqual({ id: "doc-1", name: "Copy edited", count: 13 });
    expect(await at.saved(at.first)).toEqual({ id: "doc-1", name: "Alpha", count: 14 });
    expect(await at.saved(copy)).toEqual({ id: "doc-1", name: "Copy edited", count: 13 });
    expect(await at.listed()).toBe(2);
  });
});

describe("an opening that fails", () => {
  it.each([
    ["load", 1],
    ["attach", 1],
    ["close", 1],
    ["attach", 2],
  ] as const)("leaves the shown entry attached and no entry more when the %s step fails %i time(s)", async (step, times) => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const at = await page();
    const copy = await at.library.duplicate(at.first, "Alpha copy");
    await at.edit({ count: 14 });
    at.faults[step] = times;
    await at.press("Alpha copy");
    await waitFor(() => expect(at.faults[step]).toBe(0), { timeout: 4_000 });
    await waitFor(() => expect(at.attached()).toEqual([at.first]), { timeout: 4_000 });
    expect(at.screen()).toEqual({ id: "doc-1", name: "Alpha", count: 14 });
    expect(at.shell.documentLibraryViewV1.snapshot().activeId).toBe(at.first);
    await at.edit({ count: 15 });
    expect(await at.saved(at.first)).toEqual({ id: "doc-1", name: "Alpha", count: 15 });
    expect(await at.saved(copy)).toEqual({ id: "doc-1", name: "Alpha", count: 12 });
    expect(await at.listed()).toBe(2);
  });

  it("says that the drawing is not saved while no way works, and saves it once one does", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const at = await page();
    await at.library.duplicate(at.first, "Alpha copy");
    at.faults.attach = 1_000;
    await at.press("Alpha copy");
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().retryStore).toBeDefined(), { timeout: 4_000 });
    expect(at.attached()).toEqual([]);
    at.faults.attach = 0;
    at.shell.documentLibraryViewV1.snapshot().retryStore!();
    await waitFor(() => expect(at.attached()).toEqual([at.first]), { timeout: 4_000 });
    await waitFor(() => expect(at.shell.documentLibraryViewV1.snapshot().retryStore).toBeUndefined());
    expect(await at.listed()).toBe(2);
  });
});

describe("a write from a session opened for another entry", () => {
  it("is refused and said: by the program's binding, and by the store's claim", async () => {
    const store = await createBrowserStoreV1(memoryRecordStoreV1());
    let refused = 0;
    const writers = createBrowserDocumentWritersV1(async () => ({ claim: async (id: string) => ({ role: "editor" as const, epoch: await store.claim(id) }), epoch: () => undefined, release: () => {} }) as never, () => { refused++; });
    const program = { handle: {}, instanceId: 1 }, signal = new AbortController().signal;
    expect(await writers.open("original", program, signal, async () => "bound")).toBe("bound");
    const held = new Map([["original", await store.claim("original")], ["copy", await store.claim("copy")]]);
    expect(held.get("original")).not.toBe(held.get("copy"));
    expect(await store.write("copy", new Uint8Array([1]), null, { epoch: held.get("original")! })).toEqual({ ok: false, reason: "follower" });
    expect(await store.read("copy")).toBeNull();
    const fresh = createBrowserDocumentWritersV1(async () => ({ claim: async () => ({ role: "editor" as const, epoch: 7 }), epoch: () => 7, release: () => {} }) as never, () => { refused++; });
    await fresh.open("original", program, signal, async () => "bound");
    await expect(fresh.open("copy", program, signal, async () => "bound")).rejects.toThrow("browser-document.other-entry");
    expect(refused).toBe(1);
  });
});
