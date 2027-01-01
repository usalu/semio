import {existsSync, statSync} from "node:fs";
import {join} from "node:path";
import {fresh, openFile} from "../files.ts";
import {choose, entries, example, execute, panel, ready, until, type Scenario} from "../lib.ts";
import {observedExchange} from "../exchange-observation.ts";
import fixture from "../exchange-observation.fixture.json";

const EXPORT = /Export model|Modell exportieren/u;

export const scenario: Scenario = {id: "exchange", title: "Export the document and import it again", async run(context) {
  const original = fixture.original.window, intervening = fixture.intervening.window;
  const tree = async () => (await panel(context, "artifact")).map(row => row.text).join(" | ");
  const load = (number: number) => example(context, new RegExp(`^BESTEST ${number}$`, "iu"));
  const source = await fresh(context) && await load(fixture.original.example) !== null;
  if (!context.check("exchange source opens", source && !!await until(async () => observedExchange(await tree(), original, intervening), 60_000, 500))) return;
  const all = await entries(context);
  const out = all.find(entry => EXPORT.test(entry.label));
  context.check("export offered", out, all.map(entry => entry.label).join(", ").slice(0, 300));
  if (!out) return;
  const waiting = context.page.waitForEvent("download", {timeout: 60_000}).catch(() => null);
  await choose(context, EXPORT);
  await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
  context.check("export asks for the format", await context.page.getByRole("option", {name: /^JSON$/u}).first().click({timeout: 5000}).then(() => true, () => false));
  await execute(context, "export-model");
  const download = await waiting;
  if (!context.check("export downloads a file", download, download?.suggestedFilename() ?? "no download within 60 s")) return;
  const path = join(context.out, download.suggestedFilename());
  await download.saveAs(path);
  context.check("export is not empty", existsSync(path) && statSync(path).size > 100, `${statSync(path).size} bytes`);
  const changed = await load(fixture.intervening.example) !== null;
  if (!context.check("different document opens before JSON reopen", changed && !!await until(async () => observedExchange(await tree(), intervening, original), 60_000, 500))) return;
  context.check("reopen negative control rejects intervening document", !observedExchange(await tree(), original, intervening));
  const refused = await openFile(context, path);
  context.check("open file offered", !refused, refused ?? "File menu");
  context.check("exported file opens again", !refused, refused ?? "");
  const restored = await until(async () => observedExchange(await tree(), original, intervening), 60_000, 500);
  context.check("imported document opens", !!restored && await ready(context), (await tree()).slice(0, 250));
  await context.shot("imported");
}};
