export type LibraryDocumentRow = { id: string; name: string; label: string; changed: string; dateTime: string; current: boolean };

export const openDocumentLabel = (name: string, locale: "en" | "de") => locale === "de" ? `„${name}“ öffnen` : `Open “${name}”`;

export function readLibraryRows(root: Element): LibraryDocumentRow[] {
  return [...root.querySelectorAll<HTMLElement>("li[data-semio-document-id]")].map((row) => {
    const button = row.querySelector<HTMLButtonElement>('button[data-semio-action="open"]');
    const time = row.querySelector<HTMLTimeElement>("time");
    return { id: row.getAttribute("data-semio-document-id") ?? "", name: button?.textContent?.trim() ?? "", label: button?.getAttribute("aria-label") ?? "", changed: time?.textContent?.trim() ?? "", dateTime: time?.getAttribute("datetime") ?? "", current: button?.getAttribute("aria-current") === "true" };
  });
}

export function requireLibraryDocument(rows: readonly LibraryDocumentRow[], name: string, locale: "en" | "de"): LibraryDocumentRow {
  const matches = rows.filter((row) => row.name === name && row.label === openDocumentLabel(name, locale));
  if (matches.length !== 1) throw new Error(`expected exactly one open control for ${name}; found ${matches.length}`);
  const row = matches[0]!;
  const changed = locale === "de" ? /^Geändert\s+\S/u : /^Changed\s+\S/u;
  if (!row.id || rows.filter((entry) => entry.id === row.id).length !== 1 || !changed.test(row.changed) || !Number.isFinite(Date.parse(row.dateTime))) throw new Error(`${name} has no unique saved row with a valid changed time`);
  return row;
}

/** 📂 Reads the current saved document identity from the visible browser library. */
export async function activeLibraryDocumentV1(driver: import("./bim-editor-driver.ts").Driver): Promise<string> {
  const library = driver.page.locator("[data-semio-document-library]").first();
  await driver.idle();
  await driver.press("ControlOrMeta+o");
  await library.waitFor({ state: "visible", timeout: 10000 });
  try {
    await library.locator('li[data-semio-document-id] button[data-semio-action="open"][aria-current="true"]').first().waitFor({ state: "visible", timeout: 10000 });
    const rows: ReturnType<typeof readLibraryRows> = await library.evaluate(readLibraryRows);
    const current = rows.filter(row => row.current);
    const active = current[0];
    if (current.length !== 1 || !active?.id || rows.filter(row => row.id === active.id).length !== 1) {
      throw Error("Expected one current browser library document");
    }
    return active.id;
  } finally {
    await driver.press("Escape");
    await library.waitFor({ state: "hidden", timeout: 10000 });
  }
}
