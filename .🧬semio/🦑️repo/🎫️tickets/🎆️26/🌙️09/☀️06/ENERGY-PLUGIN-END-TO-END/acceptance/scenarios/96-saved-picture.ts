/** 🖼️ Checks rendered Energy document thumbnails across two saved revisions and a browser reload. */
import {createHash} from "node:crypto";
import {PNG} from "pngjs";
import {boot, example, fill, select, until, type Context, type Scenario} from "../lib.ts";
import {menu} from "../files.ts";
import {command, families, listed} from "../model.ts";
import {EXAMPLE, fresh, ZONE} from "./90-weather.ts";
import fixture from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const library = (context: Context) => context.page.locator("[data-semio-document-library]");
const openLibrary = (context: Context) => menu(context, "file", /^Documents in this browser/u);
const save = (context: Context) => menu(context, "file", /^Save\b/u);
const row = (context: Context) => library(context).locator('[data-semio-document-id]:has([data-semio-action="open"][aria-current="true"])');
const zones = families().find(entry => entry.family === "zones")!;
const added = fixture.offlineReload.zone;
const has = async (context: Context, name: string) => (await listed(context, zones)).some(entry => entry.text.includes(name));

/** 🎨️ Captures actual displayed pixels independent of SVG serialization and blob URL identity. */
async function picture(context: Context): Promise<{id: string; digest: string} | null> {
  const image = row(context).locator('[data-semio-document-thumbnail="image"] > img');
  if (!await image.isVisible()) return null;
  const result = await image.evaluate((img: HTMLImageElement) => {
    const id = img.closest("[data-semio-document-id]")?.getAttribute("data-semio-document-id");
    if (!id || !img.complete || !img.src.startsWith("blob:") || img.naturalWidth < 16 || img.naturalHeight < 16) return null;
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 96;
    const brush = canvas.getContext("2d");
    if (!brush) return null;
    brush.drawImage(img, 0, 0, canvas.width, canvas.height);
    return {id, png: canvas.toDataURL("image/png").split(",")[1]};
  }, undefined, {timeout: 1000});
  if (!result?.png) return null;
  const {data} = PNG.sync.read(Buffer.from(result.png, "base64"));
  const first = data.readUInt32BE(0);
  if (!data.some((_, index) => index % 4 === 0 && data.readUInt32BE(index) !== first && (first & 0xff || data[index + 3]))) return null;
  return {id: result.id, digest: createHash("sha256").update(data).digest("hex")};
}

/** 💾️ Uses the normal browser library and installs nothing into the document store directly. */
async function exercise(context: Context): Promise<void> {
  const renamed = fixture.offlineReload.offlineZone.name;
  if (!context.check("example opens", await example(context, EXAMPLE) !== null)) return;
  if (!context.check("first revision authored", await select(context, "zone", ZONE) && await fill(context, "zone.name.input", renamed) && await until(() => has(context, renamed), 30_000, 200))) return;
  if (!context.check("first revision saved and library opens", await save(context) && await openLibrary(context))) return;
  const previous = (await until(() => picture(context), 45_000, 350))?.value;
  if (!context.check("stored model displays rendered geometry", previous) || !previous) return;
  await context.page.keyboard.press("Escape");
  if (!context.check("library closes", await library(context).waitFor({state: "hidden", timeout: 5000}).then(() => true, () => false))) return;
  if (!context.check("second revision adds separate geometry", await command(context, "draw-zone", added) && await until(() => has(context, added.name), 30_000, 200))) return;
  if (!context.check("same model saved again and library opens", await save(context) && await openLibrary(context))) return;
  const next = (await until(async () => {
    const current = await picture(context);
    return current?.id === previous.id && current.digest !== previous.digest ? current : null;
  }, 45_000, 350))?.value;
  if (!context.check("same document displays changed pixels", next) || !next) return;
  if (!context.check("saved geometry reopens after reload", await boot(context) !== null && await until(() => has(context, added.name), 60_000, 300))) return;
  if (!context.check("library opens after reload", await openLibrary(context))) return;
  context.check("reloaded document displays retained pixels", await until(async () => {
    const current = await picture(context);
    return current?.id === next.id && current.digest === next.digest;
  }, 45_000, 350));
}

export const scenario: Scenario = {id: "saved-picture", title: "Saved Energy model previews follow authored geometry", run: context => fresh(context, exercise)};
