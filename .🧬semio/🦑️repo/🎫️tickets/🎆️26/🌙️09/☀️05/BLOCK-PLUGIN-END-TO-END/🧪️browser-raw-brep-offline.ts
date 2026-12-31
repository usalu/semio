import assert from "node:assert/strict";
import type { Browser, Locator, Page } from "playwright";
import { savedDocumentReceipt } from "./🧪️browser-saved-document.ts";

type Placement = { id: string; url: string; root?: string };

/** 💾️ Reopen a newly picked original from a durable document on a fresh offline page. */
export async function verifyBrepOffline(
  browser: Browser,
  selector: string,
  mount: (page: Page) => Promise<Locator>,
  documents: (page: Page, world: Locator) => Promise<Locator>,
  pick: (page: Page, world: Locator) => Promise<Placement>,
  download: (page: Page, world: Locator, placement: Placement) => Promise<void>,
  activate?: (page: Page) => Promise<void>,
): Promise<void> {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  const errors: string[] = [];
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    const world = await mount(page);
    const createBlank = async (target: Page, view: Locator) => {
      const previous = await target.evaluate(() => localStorage.getItem("semio-local-documents:last"));
      const library = await documents(target, view);
      await library.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
      await library.waitFor({ state: "hidden", timeout: 30_000 });
      await target.locator("[data-semio-document-switch], [data-semio-document-opening]").first().waitFor({ state: "hidden", timeout: 45_000 });
      await target.waitForFunction(id => {
        const current = localStorage.getItem("semio-local-documents:last");
        return current !== null && current !== id;
      }, previous, { timeout: 30_000 });
      await activate?.(target);
      await view.locator("canvas").first().waitFor({ timeout: 45_000 });
    };
    await createBlank(page, world);
    const initial = await savedDocumentReceipt(page, []);
    const before = await world.evaluate(view => ({
      instances: JSON.parse(view.getAttribute("data-instances-json") ?? "[]"),
      meshes: JSON.parse(view.getAttribute("data-meshes-json") ?? "[]"),
    }));
    assert.deepEqual(before.instances, []);
    assert.deepEqual(before.meshes, []);
    const placement = await pick(page, world);
    const roots = placement.root ? [placement.root] : [];
    const saved = await savedDocumentReceipt(page, roots, initial);
    await download(page, world, placement);
    await createBlank(page, world);
    const blank = await savedDocumentReceipt(page, []);
    assert.notEqual(blank.id, saved.id);
    await page.close();

    const fresh = await context.newPage();
    fresh.on("pageerror", error => errors.push(error.message));
    const restored = await mount(fresh);
    assert.equal((await savedDocumentReceipt(fresh, [])).id, blank.id);
    assert.equal(await restored.evaluate((view, id) =>
      JSON.parse(view.getAttribute("data-instances-json") ?? "[]").some((instance: { id: string }) => instance.id === id), placement.id), false);
    const library = await documents(fresh, restored);
    const active = library.locator('[data-semio-action="open"][aria-current="true"]');
    await active.waitFor({ timeout: 30_000 });
    assert.equal(await active.locator('xpath=ancestor::*[@data-semio-document-id][1]').getAttribute("data-semio-document-id"), blank.id);
    await context.setOffline(true);
    await fresh.waitForFunction(() => !navigator.onLine);
    await library.locator('[data-semio-document-id=' + JSON.stringify(saved.id) + ']').locator('[data-semio-action="open"]').click({ timeout: 15_000 });
    await library.waitFor({ state: "hidden", timeout: 30_000 });
    await fresh.locator("[data-semio-document-switch], [data-semio-document-opening]").first().waitFor({ state: "hidden", timeout: 45_000 });
    await activate?.(fresh);
    await fresh.waitForFunction(({ selector, placement }) => {
      const view = document.querySelector(selector);
      const meshes = JSON.parse(view?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
      const instances = JSON.parse(view?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; provisional?: boolean }[];
      return instances.some(instance => instance.id === placement.id && !instance.provisional && meshes.some(mesh => mesh.id === instance.meshId && mesh.url === placement.url));
    }, { selector, placement }, { timeout: 45_000 });
    const reopened = await savedDocumentReceipt(fresh, roots);
    assert.equal(reopened.id, saved.id);
    assert.ok(reopened.revision >= saved.revision);
    await download(fresh, restored, placement);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ document: saved.id, revision: reopened.revision, originalBrepOffline: true, representation: placement.id }));
  } finally { await context.close(); }
}
