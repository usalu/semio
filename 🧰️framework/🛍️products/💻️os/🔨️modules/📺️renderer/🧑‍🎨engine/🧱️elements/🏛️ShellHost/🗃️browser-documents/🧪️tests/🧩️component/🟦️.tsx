/** 🗃️ A person reopens the last kept document and forgets a stored copy, in both shell languages. Accessible names are computed by `dom-accessibility-api`, clicks are driven by `@testing-library/user-event` (third party). */
import { createRequire } from "node:module";
import * as React from "react";
import { act, renderHook, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type * as DomAccessibilityApi from "dom-accessibility-api" with { "resolution-mode": "require" };
import { BrowserDocumentOpeningV1, BrowserDocumentsV1, useBrowserDocumentStateV1 } from "../../🟦️.tsx";
import { LocalFilesV1 } from "../../../🗂️local-catalog/📂️files/🟦️.tsx";
import bounds from "./bounds.json";
import followers from "../followers.json";
import { browserDocumentKeyV1, type BrowserDocumentMessageV1, type BrowserFolderV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

const { computeAccessibleName } = createRequire(import.meta.url)("dom-accessibility-api") as typeof DomAccessibilityApi;
const kept = [{ key: "k", path: "/@browser/os/autosave/capture", documentId: "one", format: 1, bytes: 3, savedAtMs: 0, name: "Shed" }];
const folder = { list: async () => kept, observe: () => () => {}, remove: async () => true, read: async () => undefined, rename: async () => {} } as unknown as BrowserFolderV1;
const texts = {
  en: { reopen: "Reopen last document: Shed", forget: "Forget saved copy", confirm: "Delete “Shed” from this browser? This cannot be undone." },
  de: { reopen: "Letztes Dokument wieder öffnen: Shed", forget: "Gespeicherte Kopie vergessen", confirm: "„Shed“ aus diesem Browser löschen? Das lässt sich nicht rückgängig machen." },
} as const;

function show(locale: "en" | "de", openId: string | null, onOpen = vi.fn(), onForget = vi.fn(), onNew = vi.fn()) {
  return render(<BrowserDocumentsV1 folder={folder} path={kept[0]!.path} appId="capture" locale={locale} state={openId === null ? "fresh" : "saved"} edited={false} openId={openId} onOpen={onOpen} onForget={onForget} onNew={onNew} onExport={() => {}} />);
}

const button = (view: ReturnType<typeof show>, action: string) => view.container.querySelector<HTMLElement>(`[data-semio-browser-document-action="${action}"]`);

describe("the kept documents entry", () => {
  it.each(bounds)("holds the $owner frame still while the named list scrolls", async ({ owner, locale, limit, axis }) => {
    const view = owner === "browser" ? show(locale as "en" | "de", null) : render(
      <LocalFilesV1 locale={locale} documents={[{ ...kept[0]!, schema: "test", storage: "file", target: "test", admittedAtMs: 1, surface: { pluginId: "test", appId: "capture" } }]}
        activeDocumentId={null} persisted={new Set()} onOpen={vi.fn()} />
    );
    try {
      if (owner === "browser") await waitFor(() => expect(button(view, "reopen")).not.toBeNull());
      const list = view.container.querySelector("section")!;
      expect(computeAccessibleName(list)).not.toBe("");
      expect(list.getAttribute("data-shared-border-scroll")).toBe(axis);
      expect(list.parentElement?.hasAttribute("data-shared-border-frame")).toBe(true);
      expect(list.parentElement?.classList.contains(limit)).toBe(true);
      expect(list.hasAttribute("tabindex")).toBe(false);
    } finally { view.unmount(); }
  });
  it("creates a fresh document without forgetting saved documents or reloading", async () => {
    const reload = vi.fn(), onForget = vi.fn(), onNew = vi.fn();
    vi.stubGlobal("location", { reload });
    const view = show("en", "one", vi.fn(), onForget, onNew);
    try {
      await waitFor(() => expect(button(view, "forget")).not.toBeNull());
      await userEvent.click(button(view, "new")!);
      expect(onNew).toHaveBeenCalledOnce();
      expect(onForget).not.toHaveBeenCalled();
      expect(reload).not.toHaveBeenCalled();
    } finally {
      vi.unstubAllGlobals();
      view.unmount();
    }
  });

  it("reopens a catalogued document in the current page", async () => {
    const reload = vi.fn(), onOpen = vi.fn(() => true);
    vi.stubGlobal("location", { reload });
    const view = show("en", null, onOpen);
    try {
      await waitFor(() => expect(button(view, "reopen")).not.toBeNull());
      await userEvent.click(button(view, "reopen")!);
      expect(onOpen).toHaveBeenCalledWith("one");
      expect(reload).not.toHaveBeenCalled();
    } finally {
      vi.unstubAllGlobals();
      view.unmount();
    }
  });

  it("finds workbooks in other browser folders through the shared document catalog", async () => {
    const show = vi.fn();
    const view = render(<BrowserDocumentsV1 folder={folder} path={kept[0]!.path} appId="capture" locale="en" state="saved" edited={false} openId="one" catalog={{ count: 2, show }} onOpen={() => {}} onForget={() => {}} onNew={() => {}} onExport={() => {}} />);
    try {
      const saved = button(view, "list")!;
      expect(saved.getAttribute("aria-haspopup")).toBe("dialog");
      expect(computeAccessibleName(saved)).toContain("2");
      await userEvent.click(saved);
      expect(show).toHaveBeenCalledOnce();
    } finally {
      view.unmount();
    }
  });

  it("forgets the active copy only after a confirmation and leaves its removal for the next page", async () => {
    const reload = vi.fn(), onForget = vi.fn(), onNew = vi.fn();
    vi.stubGlobal("location", { reload });
    sessionStorage.clear();
    const view = show("en", "one", vi.fn(), onForget, onNew);
    try {
      await waitFor(() => expect(button(view, "forget")).not.toBeNull());
      await userEvent.click(button(view, "forget")!);
      expect(onForget).not.toHaveBeenCalled(); expect(reload).not.toHaveBeenCalled(); expect(sessionStorage.length).toBe(0);
      await userEvent.click(button(view, "confirm-delete")!);
      expect(onForget).toHaveBeenCalledExactlyOnceWith("one"); expect(reload).toHaveBeenCalledOnce(); expect(onNew).not.toHaveBeenCalled();
      expect(JSON.parse(sessionStorage.getItem(sessionStorage.key(0)!)!)).toMatchObject({ documentId: "one" });
    } finally { sessionStorage.clear(); view.unmount(); vi.unstubAllGlobals(); }
  });

  it("keeps the remembered copy when another tab holds the document it was asked to delete", async () => {
    const onForget = vi.fn(), held = { ...folder, remove: async () => false } as BrowserFolderV1;
    const view = render(<BrowserDocumentsV1 folder={held} path={kept[0]!.path} appId="capture" locale="en" state="diverged" edited={false} openId={null} onOpen={() => {}} onForget={onForget} onNew={() => {}} onExport={() => {}} />);
    await waitFor(() => expect(button(view, "forget")).not.toBeNull());
    await userEvent.click(button(view, "forget")!);
    await userEvent.click(button(view, "confirm-delete")!);
    await waitFor(() => expect(view.getByRole("alert").textContent).toContain("is open in another tab"));
    expect(onForget).not.toHaveBeenCalled();
    view.unmount();
  });

  for (const locale of ["en", "de"] as const) {
    it(`reopens the last document (${locale})`, async () => {
      const reload = vi.fn(), onOpen = vi.fn(), view = show(locale, null, onOpen);
      vi.stubGlobal("location", { reload });
      await waitFor(() => expect(button(view, "reopen")).not.toBeNull());
      expect(computeAccessibleName(button(view, "reopen")!)).toBe(texts[locale].reopen);
      await userEvent.click(button(view, "reopen")!);
      expect([onOpen.mock.calls, reload.mock.calls.length]).toEqual([[["one"]], 1]);
      vi.unstubAllGlobals();
      view.unmount();
    });
    it(`asks before it forgets the saved copy of the open document (${locale})`, async () => {
      const view = show(locale, "one");
      await waitFor(() => expect(button(view, "forget")).not.toBeNull());
      expect(computeAccessibleName(button(view, "forget")!)).toBe(texts[locale].forget);
      await userEvent.click(button(view, "forget")!);
      expect(view.getByRole("alertdialog").textContent).toContain(texts[locale].confirm);
      expect(button(view, "confirm-delete")).not.toBeNull();
      view.unmount();
    });
  }
});

describe("opening the saved document", () => {
  for (const [locale, title, cancel, retry] of [["en", "Opening your saved document…", "Cancel", "Try again"], ["de", "Ihr gespeichertes Dokument wird geöffnet…", "Abbrechen", "Erneut versuchen"]] as const) {
    it(`covers the editor with progress and Cancel (${locale})`, async () => {
      const onCancel = vi.fn(), view = render(<BrowserDocumentOpeningV1 locale={locale} progress={{ done: 2, total: 5 }} onCancel={onCancel} />);
      expect(computeAccessibleName(view.getByRole("alertdialog"))).toBe(title);
      expect([view.getByRole("progressbar").getAttribute("value"), view.getByRole("progressbar").getAttribute("max")]).toEqual(["2", "5"]);
      await userEvent.click(view.getByRole("button", { name: cancel }));
      expect(onCancel).toHaveBeenCalledOnce();
      view.unmount();
    });
    it(`offers to try again after it could not be opened (${locale})`, async () => {
      const reload = vi.fn(), view = render(<BrowserDocumentsV1 folder={folder} path={kept[0]!.path} appId="capture" locale={locale} state="unopened" edited={false} openId={null} onOpen={() => {}} onForget={() => {}} onNew={() => {}} onExport={() => {}} />);
      vi.stubGlobal("location", { reload });
      await waitFor(() => expect(button(view, "retry")).not.toBeNull());
      await userEvent.click(button(view, "retry")!);
      expect([computeAccessibleName(button(view, "retry")!), reload.mock.calls.length]).toEqual([retry, 1]);
      vi.unstubAllGlobals();
      view.unmount();
    });
  }
});

it("keeps a disconnected follower warning with the editor that followed", async () => {
  const path = kept[0]!.path;
  const open = { documentId: "one", clientInstanceId: "client", status: null };
  let send = (_message: BrowserDocumentMessageV1) => {};
  const observed = { ...folder, observe(listener: typeof send) {
    send = listener;
    return () => { send = () => {}; };
  } };
  const view = renderHook((row: typeof followers[number]) => useBrowserDocumentStateV1(
    observed, path, row.attached ? open : null, async () => "one", "one", () => null, row.program,
  ), { initialProps: followers[0]! });
  try {
    for (const row of followers) {
      view.rerender(row);
      const writer = row.writer;
      if (writer !== null) await act(async () => send({ kind: "writer", client: open.clientInstanceId, key: browserDocumentKeyV1(path, open.documentId), writer }));
      expect(view.result.current).toBe(row.shown);
    }
  } finally {
    view.unmount();
  }
});

describe("how long opening may take", () => {
  it("counts the time without a load step, not the whole time", async () => {
    vi.useFakeTimers();
    let step = 0;
    const open = { documentId: "saved", clientInstanceId: "c", status: null };
    const view = renderHook(() => useBrowserDocumentStateV1(folder, kept[0]!.path, open, async () => "new", "new", () => step, "capture"));
    const pass = async (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
    for (; step < 5; step++) await pass(100_000);
    expect(view.result.current).toBe("opening");
    await pass(121_000);
    expect(view.result.current).toBe("unopened");
    view.unmount();
    vi.useRealTimers();
  });
});

const bandFolder = (rows: readonly object[]) => ({ list: async () => rows, observe: () => () => {}, remove: async () => true, read: async () => undefined, rename: async () => {} }) as unknown as BrowserFolderV1;

function showBand(compact: boolean, openId: string | null, onNew = vi.fn()) {
  return render(<BrowserDocumentsV1 folder={bandFolder(openId === null ? [] : kept)} path={kept[0]!.path} appId="capture" locale="en" state={openId === null ? "fresh" : "saved"} edited={false} compact={compact} openId={openId} onOpen={() => {}} onForget={() => {}} onNew={onNew} onExport={() => {}} />);
}

const marked = (root: ParentNode, name: string) => root.querySelector<HTMLElement>(`[data-semio-browser-document-action="${name}"]`);

/** 📱️ The save band keeps one row from the first paint on, so no first change moves the layout, and a phone folds its actions into one menu. */
describe("the save band", () => {
  it.each([false, true])("is there before anything was changed or kept (compact %s)", (compact) => {
    const view = showBand(compact, null);
    expect(view.getByRole("status").textContent).toContain("Not saved yet");
    view.unmount();
  });

  it("holds only the state and one menu button on a phone", async () => {
    const onNew = vi.fn(), view = showBand(true, "one", onNew);
    const band = view.container.querySelector("section")!;
    expect([...band.querySelectorAll("button")].map((button) => button.getAttribute("data-semio-browser-document-action"))).toEqual(["menu"]);
    await userEvent.click(marked(band, "menu")!);
    await waitFor(() => expect(marked(document.body, "forget")).not.toBeNull());
    expect(["list", "new", "forget", "backup"].every((name) => marked(document.body, name) !== null)).toBe(true);
    await userEvent.click(marked(document.body, "new")!);
    expect(onNew).toHaveBeenCalledOnce();
    expect(marked(document.body, "new")).toBeNull();
    view.unmount();
  });

  it("returns focus to the menu after a confirmation that came from it is cancelled", async () => {
    const view = showBand(true, "one");
    const band = view.container.querySelector("section")!;
    await userEvent.click(marked(band, "menu")!);
    await waitFor(() => expect(marked(document.body, "forget")).not.toBeNull());
    await userEvent.click(marked(document.body, "forget")!);
    await userEvent.click(await waitFor(() => marked(band, "cancel")!));
    await waitFor(() => expect(document.activeElement).toBe(marked(band, "menu")));
    view.unmount();
  });
});
