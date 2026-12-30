/** 🗝️ Two editor tabs follow one saved model and transfer its write authority without losing edits. */
import {join} from "node:path";
import starter from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import contract from "../fixtures/document-custody.json";
import {closeLibrary, currentDocumentId, library, openDocument} from "../document-library.ts";
import {menu} from "../files.ts";
import {ARTIFACT as artifactPrefix, boot, fill, labels, select, shows, until, type Context, type Scenario} from "../lib.ts";
import {ARTIFACT, command, open} from "../model.ts";
import {language} from "./90-weather.ts";

const recent = async (context: Context) => await library(context).isVisible() || await menu(context, "file", /^Recent Documents/u);
const owns = (context: Context, role: keyof typeof contract.status): Promise<boolean> => context.page.getByRole("status").and(context.page.locator(`[data-semio-save-state="${contract.status[role]}"]`)).first().waitFor({state: "visible", timeout: 60_000}).then(() => true, () => false);
const has = (context: Context, name: string) => until(async () => {
  await open(context, ARTIFACT, "zones");
  return (await labels(context, artifactPrefix)).some(row => row.text === name);
}, 60_000, 250);

async function openKept(context: Context, id: string): Promise<boolean> {
  if (!await recent(context)) return false;
  return Boolean(await until(() => openDocument(context, id), 15_000, 200));
}

async function rename(context: Context, previous: string, next: string): Promise<boolean> {
  await context.page.bringToFront();
  return Boolean(await select(context, "zone", new RegExp(`^${RegExp.escape(previous)}$`, "u")) && await fill(context, "zone.name.input", next) && await has(context, next));
}

export const scenario: Scenario = {id: "document-custody", title: "Two tabs follow and transfer a saved model", async run(second) {
  const page = await second.page.context().newPage();
  const first: Context = {...second, page, async shot(name) {await page.screenshot({path: join(second.out, `document-custody-first-${name}.png`), timeout: 5000}).catch(() => {});}};
  page.on("pageerror", (error: Error) => second.errors.push(`first custody tab ${error}`));
  page.on("console", (message: {type(): string; text(): string}) => {if (message.type() === "error") second.errors.push(message.text());});
  const [initial, writerEdit, handoverEdit] = contract.zoneNames as [string, string, string];
  const {check} = second;
  try {
    if (!check("first tab opens a new model", await boot(first) !== null && await language(first, "en") && await recent(first))) return;
    await library(first).locator('[data-semio-action="create"]').click({timeout: 8000});
    if (!check("new model is ready to draw", await shows(first, /No zones yet\. Draw one/u, 60_000))) return;
    if (!check("first tab saves the initial zone", await command(first, "draw-zone", {...starter.offlineReload.zone, name: initial}) && await has(first, initial) && await owns(first, "writer"))) return;
    if (!check("the saved document is listed", await recent(first))) return;
    const kept = await until(() => currentDocumentId(first), 30_000, 200);
    if (!check("the first tab has a kept document ID", kept) || !kept) return;
    if (!check("first tab returns to its model", await closeLibrary(first))) return;
    await second.page.bringToFront();
    if (!check("second tab opens the same saved model", await language(second, "en") && await openKept(second, kept.value) && await has(second, initial))) return;
    if (!check("second tab follows the first writer", await owns(second, "viewer"))) return;
    if (!check("the first tab saves a rename", await rename(first, initial, writerEdit) && await owns(first, "writer"))) return;
    if (!check("the rename reaches the second tab without a reload", await has(second, writerEdit))) return;
    await second.page.bringToFront();
    await second.page.getByRole("button", {name: contract.handover.en, exact: true}).click({timeout: 8000});
    if (!check("the two tabs exchange writer and viewer roles", await owns(second, "writer") && await owns(first, "viewer") && await has(second, writerEdit))) return;
    if (!check("the new writer saves to the same document", await rename(second, writerEdit, handoverEdit) && await owns(second, "writer") && await has(first, handoverEdit))) return;
    await page.close();
    if (!check("the same document reopens after both writes", await boot(second) !== null && await openKept(second, kept.value))) return;
    check("the transferred edit survives reload", await has(second, handoverEdit) && await owns(second, "writer"));
  } finally {
    if (!page.isClosed()) await page.close();
  }
}};
