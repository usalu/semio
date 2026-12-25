/** 🚫️ A document a program did not take stays unwritable and visibly so until it is loaded completely. @see ../🟦️.ts */
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";
import { UnloadedDocumentsV1 } from "../🟦️.ts";
import { UnloadedDocumentsNotice } from "../🪧️notice/🟦️.tsx";
import corpus from "./🧫️fixtures/🔣️.json";

type Step = Readonly<{ mark?: readonly unknown[]; loaded?: readonly unknown[] }>;
const row = (documentId: string, folders: readonly string[]) => ({ documentId, folders, name: documentId, cancelled: false });

describe("the record of unloaded documents", () => {
  for (const testCase of corpus.cases)
    it(testCase.id, () => {
      const documents = new UnloadedDocumentsV1();
      for (const step of testCase.steps as readonly Step[]) {
        if (step.mark) documents.mark(row(step.mark[0] as string, step.mark[1] as string[]));
        if (step.loaded) documents.loaded(step.loaded[0] as string, step.loaded[1] as string[]);
      }
      for (const [folder, documentId, held] of testCase.held as readonly (readonly [string, string, boolean])[]) expect(documents.holds(folder, documentId)).toBe(held);
    });
});

describe("the notice", () => {
  const mounted: (() => void)[] = [];
  afterEach(() => mounted.splice(0).forEach((unmount) => unmount()));
  const render = (documents: UnloadedDocumentsV1, locale: string): HTMLElement => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const host = document.body.appendChild(document.createElement("div"));
    const root = createRoot(host);
    act(() => root.render(<UnloadedDocumentsNotice locale={locale} documents={documents} />));
    mounted.push(() => {
      act(() => root.unmount());
      host.remove();
    });
    return host;
  };

  for (const [locale, words, copy] of [["en", "is not being saved", "Save a copy"], ["de", "wird nicht gespeichert", "Kopie speichern"]] as const)
    it(`is announced, operable and lasting in ${locale}, and goes with a complete load`, () => {
      const documents = new UnloadedDocumentsV1();
      let copies = 0;
      const host = render(documents, locale);
      act(() => documents.mark({ ...row("a", ["/one"]), copy: () => void (copies += 1) }));
      const alert = host.querySelector('[role="alert"]')!;
      expect(alert.textContent).toContain(words);
      const button = alert.querySelector<HTMLButtonElement>('button[data-semio-unloaded-action="copy"]')!;
      expect(button.textContent).toContain(copy);
      act(() => button.click());
      expect(copies).toBe(1);
      act(() => documents.loaded("a", ["/one"]));
      expect(host.querySelector('[role="alert"]')).toBeNull();
    });

  for (const [locale, keep, copy, download] of [
    ["en", "Keep the stored file and go on here", "Save a copy of what you see", "Download the kept file"],
    ["de", "Gespeicherte Datei behalten und hier weiterarbeiten", "Angezeigtes als Kopie speichern", "Behaltene Datei herunterladen"],
  ] as const)
    it(`offers keeping the stored file first and then its download in ${locale}`, () => {
      const documents = new UnloadedDocumentsV1();
      let downloads = 0;
      const host = render(documents, locale);
      act(() => documents.mark({ ...row("a", ["/one"]), keep: () => {}, copy: () => {}, reload: () => {} }));
      const actions = () => [...host.querySelectorAll<HTMLButtonElement>("button[data-semio-unloaded-action]")];
      expect(actions().map((button) => button.dataset.semioUnloadedAction)).toEqual(["keep", "copy", "reload", "dismiss"]);
      expect(actions()[0]!.textContent).toContain(keep);
      expect(actions()[1]!.textContent).toContain(copy);
      act(() => documents.patch(row("a", ["/one"]), { keeping: true }));
      expect(actions()[0]!.disabled).toBe(true);
      act(() => documents.patch(row("a", ["/one"]), { keeping: false, keepFailed: true }));
      expect(host.querySelector('[data-semio-unloaded-state="keepFailed"]')).not.toBeNull();
      act(() => documents.patch(row("a", ["/one"]), { keepFailed: false, keep: undefined, copy: undefined, reload: undefined, kept: { name: "a.kept-2026-12-24", download: () => void (downloads += 1) } }));
      act(() => documents.loaded("a", ["/one"]));
      expect(host.querySelector('[data-semio-unloaded-kept="a.kept-2026-12-24"]')!.textContent).toContain("a.kept-2026-12-24");
      expect(actions().map((button) => button.dataset.semioUnloadedAction)).toEqual(["download-kept", "dismiss"]);
      expect(actions()[0]!.textContent).toContain(download);
      act(() => actions()[0]!.click());
      expect(downloads).toBe(1);
      expect(documents.holds("/one", "a")).toBe(false);
    });

  it("hiding it keeps the folder unwritable", () => {
    const documents = new UnloadedDocumentsV1();
    const host = render(documents, "en");
    act(() => documents.mark(row("a", ["/one"])));
    act(() => host.querySelector<HTMLButtonElement>('button[data-semio-unloaded-action="dismiss"]')!.click());
    expect(host.querySelector('[role="alert"]')).toBeNull();
    expect(documents.holds("/one", "a")).toBe(true);
  });
});
