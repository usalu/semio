/** 📚️ Browser-backed document library locators for the release acceptance probes. */
import type {Context} from "./lib.ts";

export const LIBRARY = "[data-semio-document-library]";
const DOCUMENT_ID = "data-semio-document-id";
export const DOCUMENT_ROW = `[${DOCUMENT_ID}]`;
export const OPEN_DOCUMENT = "[data-semio-action=\"open\"]";
export const CURRENT_DOCUMENT = `${DOCUMENT_ROW}:has(${OPEN_DOCUMENT}[aria-current=\"true\"])`;
export const library = (context: Context) => context.page.locator(LIBRARY).first();
export const documentRows = (context: Context) => library(context).locator(DOCUMENT_ROW);
export const currentDocumentId = (context: Context): Promise<string | null> => library(context).locator(CURRENT_DOCUMENT).first().getAttribute(DOCUMENT_ID, {timeout: 8000}).catch(() => null);
export const documentIds = (context: Context): Promise<(string | null)[]> => documentRows(context).evaluateAll((rows: Element[]) => rows.map(row => row.getAttribute("data-semio-document-id")));
export const closeLibrary = async (context: Context): Promise<boolean> => {
  const view = library(context);
  if (!await view.locator('[data-semio-focus="close"]').click({timeout: 8000}).then(() => true, () => false)) return false;
  return view.waitFor({state: "hidden", timeout: 8000}).then(() => true, () => false);
};
export const openDocument = async (context: Context, id: string): Promise<boolean> => {
  const escaped = await context.page.evaluate((value: string) => CSS.escape(value), id);
  const row = library(context).locator(`[${DOCUMENT_ID}="${escaped}"]`);
  return row.locator(OPEN_DOCUMENT).click({timeout: 8000}).then(() => true, () => false);
};
