import {closeLibrary, currentDocumentId, library} from "../document-library.ts";
import {execute, ready, until, type Context, type Scenario} from "../lib.ts";
import {menu} from "../files.ts";
import {fresh, language} from "./90-weather.ts";

const original = 1650;
const edited = 1660;
const elevation = (context: Context, value: number) => context.page.getByRole("treeitem", {
  name: new RegExp(`^Site: lat .* elev ${value}\\.0 m$`, "u"),
}).first().isVisible();

const openLibrary = async (context: Context) => await menu(context, "file", /^Recent Documents/u) && library(context).waitFor({state: "visible", timeout: 8000}).then(() => true, () => false);

const archiveReceipt = (context: Context, id: string): Promise<string | null> => context.page.evaluate(async (documentId: string) => {
  const query = new URLSearchParams({store: "browser", documentId});
  const saved = await fetch(`/semio-documents/raw?${query}`, {cache: "no-store"});
  if (!saved.ok || saved.headers.get("content-type") !== "application/vnd.semio.document-archive") return null;
  const bytes = await saved.arrayBuffer();
  if (!bytes.byteLength) return null;
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
}, id);

export const scenario: Scenario = {id: "site-elevation", title: "Change and retain the demo site elevation", async run(context) {
  await fresh(context, async inner => {
    if (!inner.check("English interface selected", await language(inner, "en"))) return;
    if (!inner.check("Starting model shows the original site elevation", await until(() => elevation(inner, original), 30_000))) return;
    if (!inner.check("The document library opens", await openLibrary(inner))) return;
    const initialId = await currentDocumentId(inner);
    if (!inner.check("The initial document library closes", await closeLibrary(inner))) return;
    const before = initialId ? await until(() => archiveReceipt(inner, initialId), 20_000, 250) : null;
    if (initialId && !inner.check("The initial document has a saved archive", before)) return;
    if (!inner.check("The site elevation action opens", await menu(inner, "actions", /^Change Site Elevation/u))) return;
    const field = inner.page.getByRole("spinbutton", {name: "Elevation", exact: true}).first();
    await field.fill(String(edited));
    await field.press("Enter");
    if (!inner.check("The prepared elevation is submitted", await execute(inner, "change-site-elevation"))) return;
    if (!inner.check("The model shows the authored elevation", await until(() => elevation(inner, edited), 15_000))) return;
    if (!inner.check("The updated document library opens", await openLibrary(inner))) return;
    const saved = await until(() => currentDocumentId(inner), 20_000, 250);
    if (!inner.check("The edited model has a kept identity", saved && (!initialId || saved.value === initialId)) || !saved) return;
    if (!inner.check("The updated document library closes", await closeLibrary(inner))) return;
    const revision = await until(async () => {
      const current = await archiveReceipt(inner, saved.value);
      return current && current !== before?.value ? current : null;
    }, 20_000, 250);
    if (!inner.check("The exact browser archive advances for this document", revision) || !revision) return;
    await inner.page.reload({waitUntil:"domcontentloaded"});
    if (!inner.check("The editor restores the model on reload", await ready(inner))) return;
    if (!inner.check("The authored elevation survives reload", await until(() => elevation(inner, edited), 30_000))) return;
    if (!inner.check("The reloaded model keeps its exact saved identity", await openLibrary(inner) && await currentDocumentId(inner) === saved.value)) return;
    inner.check("The reloaded model comes from the same exact archive", await closeLibrary(inner) && await archiveReceipt(inner, saved.value) === revision.value);
  });
}};
