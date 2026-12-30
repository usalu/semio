import {execute, ready, until, type Context, type Scenario} from "../lib.ts";
import {menu} from "../files.ts";
import {fresh, language} from "./90-weather.ts";

const original = 1650;
const edited = 1660;
const elevation = (context: Context, value: number) => context.page.getByRole("treeitem", {
  name: new RegExp(`^Site: lat .* elev ${value}\\.0 m$`, "u"),
}).first().isVisible();

const archiveReceipt = (context: Context): Promise<string | null> => context.page.evaluate(async () => {
  const listing = await fetch("/semio-documents", {cache: "no-store"});
  if (!listing.ok) return null;
  const html = new DOMParser().parseFromString(await listing.text(), "text/html");
  const path = html.querySelector('a[href^="/semio-documents/raw?"]')?.getAttribute("href");
  if (!path) return null;
  const saved = await fetch(path, {cache: "no-store"});
  if (!saved.ok) return null;
  const digest = await crypto.subtle.digest("SHA-256", await saved.arrayBuffer());
  return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
});

export const scenario: Scenario = {id: "site-elevation", title: "Change and retain the demo site elevation", async run(context) {
  await fresh(context, async inner => {
    if (!inner.check("English interface selected", await language(inner, "en"))) return;
    if (!inner.check("Starting model shows the original site elevation", await until(() => elevation(inner, original), 30_000))) return;
    const before = await archiveReceipt(inner);
    if (!inner.check("The site elevation action opens", await menu(inner, "actions", /^Change Site Elevation/u))) return;
    const field = inner.page.getByRole("spinbutton", {name: "Elevation", exact: true}).first();
    await field.fill(String(edited));
    await field.press("Enter");
    if (!inner.check("The prepared elevation is submitted", await execute(inner, "change-site-elevation"))) return;
    if (!inner.check("The model shows the authored elevation", await until(() => elevation(inner, edited), 15_000))) return;
    if (!inner.check("The worker publishes a new saved archive", await until(async () => {
      const current = await archiveReceipt(inner);
      return current !== null && current !== before;
    }, 20_000))) return;
    await inner.page.reload({waitUntil:"domcontentloaded"});
    if (!inner.check("The editor restores the model on reload", await ready(inner))) return;
    inner.check("The authored elevation survives reload", await until(() => elevation(inner, edited), 30_000));
  });
}};
