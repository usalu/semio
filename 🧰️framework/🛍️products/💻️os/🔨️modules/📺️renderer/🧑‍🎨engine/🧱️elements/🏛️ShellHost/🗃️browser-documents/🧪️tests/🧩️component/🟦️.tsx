/** 🗃️ A person reopens the last kept document and forgets a stored copy, in both shell languages. Accessible names are computed by `dom-accessibility-api`, clicks are driven by `@testing-library/user-event` (third party). */
import { createRequire } from "node:module";
import * as React from "react";
import { act, renderHook, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type * as DomAccessibilityApi from "dom-accessibility-api" with { "resolution-mode": "require" };
import { BrowserDocumentOpeningV1, BrowserDocumentsV1, useBrowserDocumentStateV1 } from "../../🟦️.tsx";
import type { BrowserFolderV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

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

describe("how long opening may take", () => {
  it("counts the time without a load step, not the whole time", async () => {
    vi.useFakeTimers();
    let step = 0;
    const open = { documentId: "saved", clientInstanceId: "c", status: null };
    const view = renderHook(() => useBrowserDocumentStateV1(folder, kept[0]!.path, open, async () => "new", "new", () => step));
    const pass = async (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
    for (; step < 5; step++) await pass(100_000);
    expect(view.result.current).toBe("opening");
    await pass(121_000);
    expect(view.result.current).toBe("unopened");
    view.unmount();
    vi.useRealTimers();
  });
});
