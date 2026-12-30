import schema from '../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json' with { type: "json" };

const librarySelector = "[data-semio-document-library]";
const activeOpen = '[aria-current="true"][data-semio-action="open"]';
const rowsSelector = "[data-semio-document-id]";
const savedSelector = '[data-semio-save-state="saved"]';
const names = schema.definitions.Words.const;

async function word(page, key) {
  const language = (await page.locator("html").getAttribute("lang"))?.split("-")[0];
  const label = names[key]?.[language];
  if (!label) throw Error(`The Documents journey does not have a locale for ${language}`);
  return label;
}

async function libraryMenu(session, key) {
  await session.panel("ui.menuBar.file").click();
  const label = await word(session.page, key);
  await session.page.getByRole("menuitem", { name: label + "…", exact: true }).click();
}

export async function showDocumentLibraryV1(session) {
  const library = session.page.locator(librarySelector);
  if (!await library.isVisible()) await libraryMenu(session, "title");
  await library.waitFor({ state: "visible" });
  return library;
}

export const browserDocumentRowsV1 = library => library.locator(rowsSelector);
export function browserDocumentRowV1(library, id) {
  if (!/^[a-zA-Z0-9_-]+$/u.test(id)) throw Error("Invalid browser catalogue id in the Documents journey");
  return library.locator(`[data-semio-document-id="${id}"]`);
}

export const currentBrowserDocumentRowV1 = library => library.locator(`${rowsSelector}:has(${activeOpen})`);

async function browserPickerFallback(page, name, task) {
  const scope = "semio.journey.picker-fallback";
  await page.evaluate(({ scope, name }) => {
    const key = Symbol.for(scope), state = window[key] ??= new Map();
    if (state.has(name)) throw Error("A browser file action is already running");
    const prior = Object.getOwnPropertyDescriptor(window, name);
    Object.defineProperty(window, name, { configurable: true, value: undefined });
    state.set(name, prior);
  }, { scope, name });
  try {
    return await task();
  } finally {
    if (!page.isClosed()) await page.evaluate(({ scope, name }) => {
      const key = Symbol.for(scope), state = window[key];
      if (!state?.has(name)) return;
      const prior = state.get(name);
      if (prior === undefined) delete window[name];
      else Object.defineProperty(window, name, prior);
      state.delete(name);
      if (state.size === 0) delete window[key];
    }, { scope, name });
  }
}

export async function saveBrowserDocumentRowV1(session, row, path, timeout = 120000) {
  return browserPickerFallback(session.page, "showSaveFilePicker", async () => {
    const [download] = await Promise.all([
      session.page.waitForEvent("download", { timeout }),
      row.locator('[data-semio-action="save"]').click(),
    ]);
    if (!download.suggestedFilename().endsWith(".semio-document")) throw Error("The Documents library returned an unexpected file type");
    await download.saveAs(path);
    return path;
  });
}

export async function saveCurrentBrowserDocumentV1(session, path, timeout) {
  const library = await showDocumentLibraryV1(session);
  const row = currentBrowserDocumentRowV1(library);
  await row.waitFor();
  await saveBrowserDocumentRowV1(session, row, path, timeout);
  await session.page.keyboard.press("Escape");
  await library.waitFor({ state: "hidden" });
  return path;
}

export async function openBrowserDocumentFileV1(session, path, timeout = 60000) {
  return browserPickerFallback(session.page, "showOpenFilePicker", async () => {
    const library = await showDocumentLibraryV1(session);
    const [chooser] = await Promise.all([
      session.page.waitForEvent("filechooser", { timeout }),
      library.getByRole("button", { name: await word(session.page, "openFile"), exact: true }).click(),
    ]);
    await chooser.setFiles(path);
    await library.waitFor({ state: "hidden", timeout });
  });
}

export async function waitForBrowserDocumentSavedV1(session, timeout = 90000) {
  await session.page.locator(savedSelector).first().waitFor({ state: "visible", timeout });
}
