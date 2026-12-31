import {copyFileSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {example, panel, shows, text, until, type Context, type Scenario} from "../lib.ts";
import {command, download, energyModel, fresh, language, openFile} from "../files.ts";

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

export const scenario: Scenario = {id: "import", title: "Open Energy JSON, epJSON, IDF and gbXML, refuse other XML, export and open again", async run(context) {
  await fresh(context);
  const epjson = energyModel("tests", "fixtures", "bestest-600", "model.epJSON"), idf = energyModel("io", "export", "idf", "tests", "1ZoneUncontrolled.idf");
  const imperial = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const gbxml = join(context.out, "two-rooms.gbxml"), foreign = join(context.out, "not-a-building.xml");
  copyFileSync(imperial, gbxml);
  writeFileSync(foreign, '<?xml version="1.0" encoding="UTF-8"?>\n<catalog><book id="1"><title>Not a building</title></book></catalog>\n');

  await opens(context, "epJSON", epjson, ["South Wall", "Roof", "South Window West"], false);
  await opens(context, "IDF", idf, ["ZONE ONE", "Zn001:Wall001"], false);
  const nativeModel = JSON.parse(readFileSync(energyModel("tests", "fixtures", "bestest-600", "model.json"), "utf8"));
  for (const [label, file, prefix, zone] of [
    ["native Energy JSON", "native-energy-model.json", "", "Native JSON import zone"],
    ["UTF-8 BOM native Energy JSON", "native-energy-model-bom.json", "\uFEFF", "BOM JSON import zone"],
  ] as const) {
    const path = join(context.out, file);
    nativeModel.zones[0].name = zone;
    writeFileSync(path, prefix + JSON.stringify({
      schema: "energy.model", model: nativeModel, referencedModel: null, weatherLink: null, portableWeather: null,
    }));
    await opens(context, label, path, [zone, "South Wall", "South Window West"], false);
  }
  await opens(context, "gbXML", gbxml, ["a-south", "South window"], true);
  await opens(context, "gbXML saved as xml", imperial, ["a-south", "South window"], true);
  const qualified = join(context.out, "qualified-two-rooms.gbxml");
  const originalXml = readFileSync(imperial, "utf8");
  writeFileSync(qualified, originalXml.replace("<gbXML ", '<building:gbXML xmlns:building="http://www.gbxml.org/schema" ').replace("</gbXML>", "</building:gbXML>"));
  const previousWarning = context.page.locator('[data-semio-transient-notice][data-notice-code="energy.import.report"]');
  if (await previousWarning.isVisible()) await previousWarning.getByRole("button").last().click({timeout: 5000});
  await opens(context, "qualified gbXML", qualified, ["a-south", "South window"], true);
  for (const [label, orderMark, bigEndian] of [
    ["UTF-16LE gbXML", [0xff, 0xfe], false],
    ["UTF-16BE gbXML", [0xfe, 0xff], true],
  ] as const) {
    if (await previousWarning.isVisible()) await previousWarning.getByRole("button").last().click({timeout: 5000});
    const encoded = Buffer.from(originalXml.replace("UTF-8", "UTF-16"), "utf16le");
    if (bigEndian) encoded.swap16();
    const path = join(context.out, bigEndian ? "two-rooms-be.gbxml" : "two-rooms-le.gbxml");
    writeFileSync(path, Buffer.concat([Buffer.from(orderMark), encoded]));
    await opens(context, label, path, ["a-south", "South window"], true);
  }

  const before = await tree(context);
  const rootCases = JSON.parse(readFileSync(energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "root-route.json"), "utf8")) as {kind: string; xml: string; accepted: boolean}[];
  for (const kind of ["nested root lookalike", "foreign default namespace"]) {
    const row = rootCases.find(item => item.kind === kind && !item.accepted);
    if (!row) throw Error("Missing gbXML root case " + kind);
    const path = join(context.out, kind.replaceAll(" ", "-") + ".xml");
    writeFileSync(path, row.xml);
    const alert = context.page.locator('[data-semio-transient-notice][data-notice-code="energy.import.not-gbxml"]');
    if (await alert.isVisible()) await alert.getByRole("button").last().click({timeout: 5000});
    await alert.waitFor({state: "hidden", timeout: 5000});
    await openFile(context, path);
    const freshAlert = alert.filter({hasText: /Nothing was imported: this XML file is not a gbXML building model/u});
    context.check(kind + " refused", await freshAlert.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
    context.check(kind + " leaves model intact", await tree(context) === before);
  }
  const previousRefusal = context.page.locator('[data-semio-transient-notice][data-notice-code="energy.import.not-gbxml"]');
  if (await previousRefusal.isVisible()) await previousRefusal.getByRole("button").last().click({timeout: 5000});
  await previousRefusal.waitFor({state: "hidden", timeout: 5000});
  await openFile(context, foreign);
  context.check("wrong XML refused", await shows(context, /Nothing was imported: this XML file is not a gbXML building model/u, 20_000), (await text(context)).match(/(Nothing|refus|cannot)[^\n]{0,200}/iu)?.[0] ?? "no message");
  context.check("wrong XML changes nothing", await tree(context) === before);
  const malformedLaw = JSON.parse(readFileSync(energyModel("editor", "file-transfer", "tests", "unit", "gbxml-refusal.json"), "utf8"));
  const malformedCode = "energy.import.malformed-gbxml";
  const malformed = malformedLaw.cases.find((row: {encoding: string; code: string}) => row.encoding === "utf8" && row.code === malformedCode);
  if (!malformed) throw Error("Missing malformed gbXML browser fixture");
  const malformedPath = join(context.out, "invalid-building.gbxml");
  writeFileSync(malformedPath, malformed.xml);
  const malformedAlert = context.page.locator(`[data-semio-transient-notice][data-notice-code="${malformedCode}"]`);
  for (const locale of ["en", "de"] as const) {
    if (!await language(context, locale) ||
        !await until(async () => await context.page.locator("html").getAttribute("lang") === locale, 10_000, 250)) {
      throw Error("Could not select language for the gbXML refusal check: " + locale);
    }
    if (await malformedAlert.isVisible()) await malformedAlert.getByRole("button").last().click({timeout: 5000});
    await malformedAlert.waitFor({state: "hidden", timeout: 5000});
    if (!await holds(context, ["a-south", "South window"])) throw Error("The authored gbXML model is missing before the refusal check");
    const model = await tree(context);
    const refusal = await openFile(context, malformedPath);
    context.check(`${locale}: malformed gbXML accepted by the file dialog`, !refusal, refusal ?? "");
    const localized = malformedAlert.filter({hasText: malformedLaw.labels[malformedCode][locale]});
    context.check(`${locale}: malformed gbXML refusal is localized`, await localized.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
    context.check(`${locale}: malformed gbXML leaves model intact`, await tree(context) === model);
  }
  await context.shot("refused");
  if (await malformedAlert.isVisible()) await malformedAlert.getByRole("button").last().click({timeout: 5000});
  if (!await language(context, "en") ||
      !await until(async () => await context.page.locator("html").getAttribute("lang") === "en", 10_000, 250)) {
    throw Error("Could not restore English after the gbXML refusal check");
  }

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
