import {copyFileSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {example, panel, shows, text, until, type Context, type Scenario} from "../lib.ts";
import {command, download, energyModel, fresh, openFile} from "../files.ts";

const NOTICE = /Opened with \d+ skipped or approximated entries/u;
const tree = async (context: Context) => (await panel(context, "artifact")).map(row => row.text).join(" | ");
const holds = async (context: Context, names: string[]) => Boolean(await until(async () => {const rows = await tree(context); return names.every(name => rows.includes(name));}, 60_000, 500));

/** 🔂️ Opens one fixture and checks the content it must bring. */
async function opens(context: Context, label: string, path: string, names: string[], notice: boolean): Promise<void> {
  const refused = await openFile(context, path);
  context.check(`${label} accepted by the file dialog`, !refused, refused ?? "");
  context.check(`${label} opens`, await holds(context, names), (await tree(context)).slice(0, 250));
  if (notice) context.check(`${label} notice`, await shows(context, NOTICE, 20_000), (await text(context)).match(/Opened with[^\n]{0,200}/u)?.[0] ?? "no notice");
  await context.shot(label);
}

export const scenario: Scenario = {id: "import", title: "Open epJSON, IDF and gbXML, refuse other XML, export and open again", async run(context) {
  await fresh(context);
  const epjson = energyModel("tests", "fixtures", "bestest-600", "model.epJSON"), idf = energyModel("io", "export", "idf", "tests", "1ZoneUncontrolled.idf");
  const imperial = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const gbxml = join(context.out, "two-rooms.gbxml"), foreign = join(context.out, "not-a-building.xml");
  copyFileSync(imperial, gbxml);
  writeFileSync(foreign, '<?xml version="1.0" encoding="UTF-8"?>\n<catalog><book id="1"><title>Not a building</title></book></catalog>\n');

  await opens(context, "epJSON", epjson, ["South Wall", "Roof", "South Window West"], false);
  await opens(context, "IDF", idf, ["ZONE ONE", "Zn001:Wall001"], false);
  await opens(context, "gbXML", gbxml, ["a-south", "South window"], true);
  await opens(context, "gbXML saved as xml", imperial, ["a-south", "South window"], true);

  const before = await tree(context);
  await openFile(context, foreign);
  context.check("wrong XML refused", await shows(context, /Nothing was imported: this XML file is not a gbXML building model/u, 20_000), (await text(context)).match(/(Nothing|refus|cannot)[^\n]{0,200}/iu)?.[0] ?? "no message");
  context.check("wrong XML changes nothing", await tree(context) === before);
  await context.shot("refused");

  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  const original = JSON.parse(readFileSync(epjson, "utf8"));
  const count = (document: Record<string, object>, kind: string) => Object.keys(document[kind] ?? {}).length;
  for (const [format, option, extension] of [["epjson", "EnergyPlus epJSON", ".epjson"], ["idf", "EnergyPlus IDF", ".idf"]] as const) {
    const file = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: option, option: true}]));
    if (!context.check(`export ${format}`, file?.name.toLowerCase().endsWith(extension), file?.name ?? "no download")) continue;
    if (format === "epjson") {
      const written = JSON.parse(file!.text);
      context.check("exported epJSON holds the model", ["Zone", "BuildingSurface:Detailed", "FenestrationSurface:Detailed"].every(kind => count(written, kind) === count(original, kind)), Object.keys(written).join(", ").slice(0, 300));
    } else {
      const surfaces = file!.text.match(/^\s*BuildingSurface:Detailed,/gmu)?.length ?? 0;
      context.check("exported IDF holds the model", /^\s*Version,\s*25\.2/mu.test(file!.text) && surfaces === count(original, "BuildingSurface:Detailed"), `${surfaces} surfaces`);
    }
    const other = await openFile(context, gbxml);
    if (!context.check(`${format}: different model opens before reopening`, !other && await holds(context, ["a-south", "South window"]), other ?? (await tree(context)).slice(0, 250))) continue;
    const reopened = await openFile(context, file!.path);
    if (!context.check(`${format}: export accepted by file dialog`, !reopened, reopened ?? "")) continue;
    const restored = await until(async () => {const rows = await tree(context); return ["South Wall", "East Wall", "Roof", "South Window East"].every(name => rows.includes(name)) && !rows.includes("a-south");}, 60_000, 500);
    context.check(`${format} export opens again`, restored, (await tree(context)).slice(0, 250));
    await context.shot("again-" + format);
  }
}};
