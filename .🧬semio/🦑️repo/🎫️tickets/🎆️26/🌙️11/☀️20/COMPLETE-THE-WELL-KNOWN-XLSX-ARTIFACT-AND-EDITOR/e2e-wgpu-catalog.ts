import type {Page} from "playwright";

const localFilePrefix = "s-local-file.";
const chromeWindow = "shell.chrome";

export type CatalogControl = {readonly id: string; readonly name: string};
export type CatalogNode = {
  readonly window: string | null;
  readonly key: string | null;
  readonly role: string | null;
  readonly name: string | null;
};

/** 🪪 Reads one exact WGPU catalog identity from a visible native button. */
export function catalogControl(node: CatalogNode): CatalogControl | null {
  if (
    node.window !== chromeWindow || node.role !== "button" || !node.name
    || !node.key?.startsWith(localFilePrefix)
  ) return null;
  const id = node.key.slice(localFilePrefix.length);
  return id ? {id, name: node.name} : null;
}

/** 📂 Selects the unique catalog identity introduced by a named test import. */
export function newCatalogControl(
  before: readonly CatalogControl[], after: readonly CatalogControl[], name: string,
): CatalogControl | null {
  const prior = new Set(before.map(control => control.id));
  const introduced = after.filter(control => control.name === name && !prior.has(control.id));
  return introduced.length === 1 ? introduced[0]! : null;
}

/** 🔄 Verifies that the exact imported identity survived a reload. */
export function sameCatalogControl(
  afterReload: readonly CatalogControl[], expected: CatalogControl,
): CatalogControl | null {
  const exact = afterReload.filter(control => control.id === expected.id);
  return exact.length === 1 && exact[0]?.name === expected.name ? exact[0] : null;
}

function catalogNodes(page: Page) {
  return page.locator('[data-window="shell.chrome"][data-node-key^="s-local-file."]:visible');
}

/** 👁 Reads the current visible catalog band from the native accessibility mirror. */
export async function visibleWgpuCatalog(page: Page): Promise<CatalogControl[]> {
  const nodes = await catalogNodes(page).evaluateAll(elements => elements.map(element => ({
    window: element.getAttribute("data-window"),
    key: element.getAttribute("data-node-key"),
    role: element.getAttribute("role") ?? (element.tagName === "BUTTON" ? "button" : null),
    name: element.getAttribute("aria-label"),
  })));
  return nodes.flatMap(node => {
    const control = catalogControl(node);
    return control === null ? [] : [control];
  });
}

/** ⌨️ Opens the exact visible native row after revalidating its accessible name. */
export async function openWgpuCatalogControl(page: Page, expected: CatalogControl): Promise<void> {
  const escapedKey = await page.evaluate(key => CSS.escape(key), localFilePrefix + expected.id);
  const control = catalogNodes(page)
    .and(page.locator(`[data-node-key=${escapedKey}][data-actionable="true"]`))
    .and(page.getByRole("button", {name: expected.name, exact: true}));
  if (await control.count() !== 1) throw new Error("Expected one visible native row for the captured catalog ID");
  await control.press("Enter");
}
