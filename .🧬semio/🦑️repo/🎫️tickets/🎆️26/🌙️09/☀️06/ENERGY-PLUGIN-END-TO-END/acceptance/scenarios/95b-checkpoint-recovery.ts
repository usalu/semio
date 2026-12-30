/** 🩹️ A damaged saved checkpoint reopens the preceding model and leaves the original bytes available for recovery. */
import store from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json";
import sample from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {inspectCheckpoint, type CheckpointProbe} from "../checkpoint-fault.ts";
import {closeLibrary, currentDocumentId, library, openDocument} from "../document-library.ts";
import {menu} from "../files.ts";
import {boot, shows, until, type Context, type Scenario} from "../lib.ts";
import {command, families, listed} from "../model.ts";
import {language} from "./90-weather.ts";

const name = {valid: "Recovery intact zone", damaged: "Recovery missing latest zone"};
const zoneFamily = families().find(family => family.family === "zones")!;
const recent = async (context: Context) => await library(context).isVisible() || await menu(context, "file", /^Recent Documents/u);
const has = async (context: Context, zone: string) => (await listed(context, zoneFamily)).some(row => row.text.includes(zone));
const head = (context: Context, query: CheckpointProbe) => context.page.evaluate(inspectCheckpoint, query) as ReturnType<typeof inspectCheckpoint>;

export const scenario: Scenario = {id: "checkpoint-recovery", title: "A damaged model reopens the previous saved checkpoint", async run(context) {
  const {check, page} = context;
  if (!check("the document library opens", await language(context, "en") && await recent(context))) return;
  await library(context).locator('[data-semio-action="create"]').click({timeout: 8000});
  if (!check("a clean editor is ready", await shows(context, /No zones yet\. Draw one/u, 60_000))) return;
  if (!check("the first zone is written", await command(context, "draw-zone", {...sample.offlineReload.zone, name: name.valid}) && await until(() => has(context, name.valid), 40_000, 250))) return;
  if (!check("the first save has a library entry", await recent(context))) return;
  const kept = await until(() => currentDocumentId(context), 30_000, 250);
  if (!check("the entry has a stable ID", kept) || !kept) return;
  const query = {database: store.definitions.Policy.const.name, document: kept.value};
  const before = await until(() => head(context, query), 30_000, 250);
  if (!check("the first checkpoint has complete bytes", before && before.value.accountedBytes > 0 && before.value.accountedBytes === before.value.checkpointBytes) || !before) return;
  if (!check("the library closes", await closeLibrary(context))) return;
  if (!check("a second zone is written", await command(context, "draw-zone", {...sample.offlineReload.offlineZone, name: name.damaged}) && await until(() => has(context, name.damaged), 40_000, 250))) return;
  const latest = await until(async () => {
    const stored = await head(context, query);
    return stored && stored.revision > before.value.revision && stored.hash !== before.value.hash && stored.accountedBytes === stored.checkpointBytes && stored;
  }, 30_000, 250);
  if (!check("the second checkpoint is committed", latest) || !latest) return;
  const manifest = await page.goto(new URL("/release.json", context.url).href);
  if (!check("the editor stops before recovery is injected", manifest?.ok() && manifest.headers()["content-type"]?.startsWith("application/json"))) return;
  const fault = await head(context, {...query, truncate: latest.value.revision});
  if (!check("only the exact stored head is shortened", fault?.revision === latest.value.revision && fault.hash === latest.value.hash && fault.accountedBytes === latest.value.accountedBytes && fault.checkpointBytes === Math.floor(latest.value.checkpointBytes / 2)) || !fault) return;
  const notice = page.getByText(store.definitions.Messages.const.recovered.en, {exact: true}).first().waitFor({state: "visible", timeout: 90_000}).then(() => true, () => false);
  if (!check("the editor starts after damage", await boot(context) !== null)) return;
  if (!await has(context, name.valid)) {
    if (!check("the same damaged model remains listed", await recent(context) && await until(() => openDocument(context, kept.value), 15_000, 250))) return;
  }
  if (!check("the previous revision opens with a recovery notice", await notice && await until(() => has(context, name.valid), 60_000, 250) && !await has(context, name.damaged))) return;
  const unchanged = await head(context, query);
  check("the damaged head remains available with exact metadata", unchanged?.revision === fault.revision && unchanged.hash === fault.hash && unchanged.accountedBytes === fault.accountedBytes && unchanged.checkpointBytes === fault.checkpointBytes);
}};
