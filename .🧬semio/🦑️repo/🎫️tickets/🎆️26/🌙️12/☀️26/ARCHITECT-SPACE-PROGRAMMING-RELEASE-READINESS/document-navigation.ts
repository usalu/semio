import assert from "node:assert/strict";
import { type Locator, type Page } from "playwright";

/** 🗂️ Reads and switches locally kept documents through their owning list. */
export function documentNavigationV1(page: Page, shell: Locator) {
  const controls = shell.locator('[data-semio-browser-documents]');
  const button = controls.locator('[data-semio-browser-document-action="list"]');
  const dialog = shell.locator('[data-semio-documents]');
  async function show() {
    if (await dialog.isVisible()) return "catalog" as const;
    if (await button.getAttribute("aria-expanded") === "true") return "inline" as const;
    const kind = await button.getAttribute("aria-haspopup") === "dialog" ? "catalog" : "inline";
    await button.click({ timeout: 30_000 });
    if (kind === "catalog") await dialog.waitFor({ timeout: 30_000 });
    return kind;
  }
  async function hide(kind: "catalog" | "inline") {
    if (kind === "catalog") { await page.keyboard.press("Escape"); await dialog.waitFor({ state: "hidden", timeout: 30_000 }); }
    else if (await button.getAttribute("aria-expanded") === "true") await button.click({ timeout: 30_000 });
  }
  async function active() {
    const kind = await show();
    const node = kind === "catalog" ? dialog.locator('[data-document-open][aria-current="true"]') : controls.locator('[data-semio-browser-document][aria-current="true"]');
    await node.waitFor({ timeout: 30_000 });
    const id = await node.getAttribute(kind === "catalog" ? "data-document-open" : "data-semio-browser-document");
    assert.ok(id, "The active kept document has no identity");
    await hide(kind);
    return id;
  }
  async function waitForIdentity(expected: (id: string) => boolean, timeout: number) {
    const deadline = Date.now() + timeout;
    while (Date.now() < deadline) {
      const id = await active();
      if (expected(id)) return id;
      await page.waitForTimeout(200);
    }
    throw new Error("The active kept document identity did not change as expected");
  }
  async function open(id: string) {
    const kind = await show();
    const quoted = JSON.stringify(id);
    const target = kind === "catalog" ? dialog.locator('[data-document-open=' + quoted + ']') : controls.locator('[data-semio-browser-document=' + quoted + '] [data-semio-browser-document-action="open"]');
    await target.click({ timeout: 30_000 });
  }
  return { active, waitForIdentity, open };
}
