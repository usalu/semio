//! 📤️ Native IFC shell transfers for mounted acceptance journeys.
import { clickCommandRow, clickUncovered, unfoldActionsRail } from "@semio-tech/framework-os-dev/testing/program-matrix";
import { expect, type Page } from "../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
const SHELL_READY_TIMEOUT_MS=120_000;

/** 🧾️ Observes sizes of immutable Blob pages at the real IFC anchor handoff. */
function observeIfcDownloadPages(page: Page) {
  return page.evaluateHandle(() => {
    const originalBlob = window.Blob;
    const originalCreate = URL.createObjectURL;
    const pages = new WeakMap<Blob, number[]>();
    const blobsByUrl = new Map<string, number[]>();
    let delivery: { filename: string; pageBytes: number[] } | undefined;
    window.Blob = new Proxy(originalBlob, {
      construct(target, args, newTarget) {
        const blob: Blob = Reflect.construct(target, args, newTarget);
        const parts = args[0];
        if (blob.type === "application/x-ifc" && Array.isArray(parts) && parts.every(part => part instanceof originalBlob)) {
          pages.set(blob, parts.map((part: Blob) => part.size));
        }
        return blob;
      },
    });
    URL.createObjectURL = (value: Blob | MediaSource) => {
      const url = originalCreate.call(URL, value);
      const pageBytes = value instanceof originalBlob ? pages.get(value) : undefined;
      if (pageBytes) blobsByUrl.set(url, pageBytes);
      return url;
    };
    const observe = (event: MouseEvent) => {
      if (!(event.target instanceof HTMLAnchorElement)) return;
      const pageBytes = blobsByUrl.get(event.target.href);
      if (pageBytes) delivery = { filename: event.target.download, pageBytes };
    };
    document.addEventListener("click", observe, true);
    return {
      pagesFor: (filename: string) => delivery?.filename === filename ? delivery.pageBytes : [],
      stop: () => {
        document.removeEventListener("click", observe, true);
        window.Blob = originalBlob;
        URL.createObjectURL = originalCreate;
      },
    };
  });
}

/** 📤️ Opens and exports native IFC through the shell file actions. */
export function nativeIfcTransfers(page: Page, paneSelector: string) {
  const scope = page.locator(paneSelector);
  const action = async (id: string) => {
    const selector = `${paneSelector} [data-slot="window-action-pane"] [id="action.${id}"]`;
    if (await page.locator(selector).count() === 0) await unfoldActionsRail(page);
    if (await clickUncovered(page, selector) === "absent") {
      expect(await clickCommandRow(page, id), `Missing IFC action ${id}`).not.toBe("absent");
    }
  };
  const currentDocumentId = () => scope.locator('[data-semio-local-document-id][aria-current="true"]')
    .evaluateAll(entries => entries[0]?.getAttribute("data-semio-local-document-id") ?? null);
  const waitForDocumentAfter = (previous: string | null) => expect.poll(async () => {
    const current = await currentDocumentId();
    return current !== null && current !== previous;
  }, { timeout: SHELL_READY_TIMEOUT_MS }).toBe(true);
  const open = async (name: string, buffer: Buffer) => {
    const previous = await currentDocumentId();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), action("openArtifactFile")]);
    await chooser.setFiles({ name, mimeType: /\.ifczip$/iu.test(name) ? "application/zip" : "application/x-ifc", buffer });
    await waitForDocumentAfter(previous);
    await expect(scope.locator('[data-notice-code="shell.documentTransfer.file-opened"]').last()).toBeVisible();
  };

  const exported = async (requirePagedDelivery = false): Promise<Buffer> => {
    const witness = requirePagedDelivery ? await observeIfcDownloadPages(page) : undefined;
    try {
      const [download] = await Promise.all([page.waitForEvent("download"), action("saveArtifactFile")]);
      expect(download.suggestedFilename()).toMatch(/\.ifc$/i);
      const chunks: Buffer[] = [];
      for await (const chunk of await download.createReadStream()) chunks.push(chunk);
      const bytes = Buffer.concat(chunks);
      if (witness) {
        const pages = await witness.evaluate((observer, filename) => observer.pagesFor(filename), download.suggestedFilename());
        expect(pages, "The shell hands immutable IFC pages to the browser download").not.toEqual([]);
        expect(pages.reduce((sum, size) => sum + size, 0)).toBe(bytes.length);
      }
      return bytes;
    } finally {
      if (witness) {
        await witness.evaluate(observer => observer.stop());
        await witness.dispose();
      }
    }
  };
  const create = async () => {
    const previous = await currentDocumentId();
    expect(await clickCommandRow(page, "os.newDocument")).not.toBe("absent");
    await waitForDocumentAfter(previous);
  };
  const historyCursor = async (): Promise<number> => {
    const current = await scope.locator("[data-history-json]").last().getAttribute("data-history-json");
    return JSON.parse(current ?? "{}").cursor;
  };
  return { action, open, exported, create, historyCursor, currentDocumentId };
}

