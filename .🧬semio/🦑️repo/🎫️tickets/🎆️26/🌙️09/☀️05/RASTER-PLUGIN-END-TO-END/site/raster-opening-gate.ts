import type { Page } from "playwright";

/** 🚪️ Waits for the visible document-opening cover to retire. */
export async function waitForDocumentOpening(page: Page, timeout: number): Promise<void> {
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout });
}

/** 🆕️ Waits for File New to publish an empty composite and finish opening. */
export async function waitForNewRasterDocumentV1(page: Page, locale: string, timeout: number): Promise<boolean> {
  const started = performance.now();
  const remaining = () => Math.max(1, timeout - (performance.now() - started));
  const name = locale.startsWith("de") ? "Ohne Speichern fortfahren" : "Continue without saving";
  const discard = page.getByRole("alertdialog").getByRole("button", { name, exact: true }).filter({ visible: true });
  const empty = page.locator('[data-surface-id$=":raster-composite"][data-layers-json="[]"]').filter({ visible: true });
  await discard.or(empty).first().waitFor({ timeout: remaining() });
  const prompted = await discard.isVisible();
  if (prompted) await discard.click({ timeout: remaining() });
  await empty.waitFor({ timeout: remaining() });
  await waitForDocumentOpening(page, remaining());
  return prompted;
}

/** 🪪️ Reads the bound document from the active Raster canvas' owning scroll surface. */
export function currentRasterDocumentIdV1({ selector, previous }: { selector: string; previous?: string }, root: Document = document): string | null {
  const visible = [...root.querySelectorAll(selector)].filter(node =>
    node.getClientRects().length > 0 && root.defaultView?.getComputedStyle(node).visibility === "visible"
  );
  const active = visible.filter(node => node.closest('[data-slot="window"]')?.getAttribute("data-active") === "true");
  const candidates = active.length ? active : visible;
  if (candidates.length !== 1) return null;
  const identity = candidates[0]!.closest("[data-surface-document-id]")?.getAttribute("data-surface-document-id");
  return identity && identity !== previous ? identity : null;
}
