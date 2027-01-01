import {copyFileSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {example, INSPECTOR, panel, shows, text, until, type Context, type Scenario} from "../lib.ts";
import {choose, command, download, energyModel, fresh, language, openFile} from "../files.ts";
import {control, counts, deselect, families, host, pick, redo, reveal, undo} from "../model.ts";
import fixture from "../gbxml-opening-observation.json" with {type: "json"};
import {withOmittedEpjsonDoor, withOmittedIdfDoor, type EnergyPlusOpening} from "../energyplus-opening-fixture.ts";
import {openingReceipt, observedDoorPreview, retainsImportedDoor, sameImportedDoor, withConvertedGbxmlDoor, withOmittedGbxmlOpening, type ConvertedGbxmlDoor} from "../gbxml-opening-observation.ts";

const openingAlert = (context: Context) => context.page.locator(`[data-semio-transient-notice][data-notice-code="${fixture.noticeCode}"]`).last();
const doorInWorld = async (context: Context, selected = false): Promise<string | null> => {
  const viewport = host(context);
  const read = (name: string) => viewport.getAttribute(name, {timeout: 3000}).then((value: string | null) => JSON.parse(value ?? "null"));
  const [meshes, instances, selection] = await Promise.all([
    read("data-meshes-json"), read("data-instances-json"), selected ? read("data-selection-json") : undefined,
  ]);
  return observedDoorPreview(meshes, instances, selection);
};

async function clearOpeningAlert(context: Context): Promise<void> {
  const alert = openingAlert(context);
  if (await alert.isVisible()) await alert.getByRole("button").last().click({timeout: 5000});
  await alert.waitFor({state: "hidden", timeout: 5000});
}

const receivedOpenings = (context: Context, locale: "en" | "de", omitted?: string, converted?: string) => until(async () => {
  const alert = openingAlert(context);
  if (!await alert.isVisible()) return false;
  const message = await alert.innerText({timeout: 1000});
  return openingReceipt(message, locale, Number(omitted !== undefined), Number(converted !== undefined)) &&
    (!omitted || message.includes(omitted)) && (!converted || message.includes(converted));
}, 20_000, 100);
const tree = async (context: Context) => (await panel(context, "artifact")).map(row => row.text).join(" | ");
const holds = async (context: Context, names: string[]) => Boolean(await until(async () => {const rows = await tree(context); return names.every(name => rows.includes(name));}, 60_000, 500));

type Infiltration = {id: number; method: string; flow_per_exterior_area_m3_s_m2: number};

const savedInfiltrations = async (context: Context): Promise<Infiltration[] | null> => {
  const file = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: "JSON", option: true}]));
  const flows = file && JSON.parse(file.text)?.model?.infiltrations;
  return Array.isArray(flows) ? flows : null;
};

/** 🧱 Changes the basis and rate of the all-exterior row using its real inspector and history. */
async function editWallInfiltration(context: Context, locale: "en" | "de", flow: Infiltration): Promise<void> {
  const labels = locale === "en"
    ? {units: /^SI \(metric\)$/u, area: "Per exterior area", wall: "Per exterior wall area", rate: "Flow per exterior wall area"}
    : {units: /^SI \(metrisch\)$/u, area: "Je Außenfläche", wall: "Je Außenwandfläche", rate: "Volumenstrom je Außenwandfläche"};
  const method = '[id$="/'+INSPECTOR+'.load.method.select"]';
  const units = '[id$="/'+INSPECTOR+'.results.units.select"]';
  const rate = "load.flowPerExteriorAreaM3SM2";
  const family = families().find(row => row.family === "infiltrations");
  if (!context.check(`${locale}: infiltration editor is available`, family)) return;
  await deselect(context);
  if (!context.check(`${locale}: infiltration authoring uses metric units`,
    await reveal(context, units, INSPECTOR) && await choose(context, units, labels.units))) return;
  const item = (await counts(context, family!, 2))?.value.find(row => row.key === String(flow.id));
  if (!context.check(`${locale}: all-exterior infiltration is selectable`, item && await pick(context, item.key, "load.method"))) return;

  const showsMethod = (label: string) => until(async () =>
    (await control(context, "load.method.select"))?.innerText().then((text: string) => text.trim() === label, () => false), 12_000, 150);
  const showsPreview = (area: number, storedRate: number) => until(async () => {
    const expected = [[area, "area"], [area * storedRate * 3600, "flow"]] as const;
    for (const [value, field] of expected) {
      const row = await control(context, `infiltration.design.${field}`);
      const number = String(Number(value.toFixed(9))).replace(".", "[.,]");
      if (!row || !new RegExp(`(?:^|[^\\d])${number}(?![\\d.,])`, "u").test(await row.innerText())) return false;
    }
    return true;
  }, 12_000, 150);
  const walls = 2 * (8 + 6) * 2.7;
  const allExterior = walls + 2 * 8 * 6;
  if (!context.check(`${locale}: inspector reads the imported all-exterior basis`,
    await showsMethod(labels.area) && await showsPreview(allExterior, flow.flow_per_exterior_area_m3_s_m2))) return;
  if (!context.check(`${locale}: inspector authors the wall-only basis`,
    await choose(context, method, new RegExp(`^${labels.wall}$`, "u")) && await showsMethod(labels.wall) &&
    await showsPreview(walls, flow.flow_per_exterior_area_m3_s_m2))) return;
  await undo(context);
  if (!context.check(`${locale}: undo restores the all-exterior airflow basis`, await showsMethod(labels.area))) return;
  await redo(context);
  if (!context.check(`${locale}: redo restores the wall-only airflow basis`, await showsMethod(labels.wall))) return;

  const rateRow = await control(context, rate);
  const input = await control(context, `${rate}.input`);
  if (!context.check(`${locale}: wall airflow field retains the rate with its localized units`,
    rateRow && input && (await rateRow.innerText()).includes(`${labels.rate} (m³/(s·m²))`)
      && Number(await input.inputValue()) === flow.flow_per_exterior_area_m3_s_m2)) return;
  const step = Number(await input.getAttribute("step"));
  if (!context.check(`${locale}: wall airflow field supports small adjustments`, step > 0 && step <= 0.0001, String(step))) return;
  const authoredRate = 0.00024;
  await input.fill(String(authoredRate));
  await input.press("Tab");
  const showsRate = (expected: number) => until(async () => {
    const current = await control(context, `${rate}.input`);
    return current && Number(await current.inputValue()) === expected;
  }, 12_000, 150);
  await undo(context);
  if (!context.check(`${locale}: undo restores the prior wall airflow rate`, await showsRate(flow.flow_per_exterior_area_m3_s_m2))) return;
  await redo(context);
  if (!context.check(`${locale}: redo restores the precise wall airflow rate`,
    await showsRate(authoredRate) && await showsPreview(walls, authoredRate))) return;

  const flows = await savedInfiltrations(context);
  context.check(`${locale}: native JSON saves the authored wall-only airflow and precise rate`, flows?.length === 2 &&
    flows.some(row => row.id === flow.id && row.method === "PerExteriorWallArea" && row.flow_per_exterior_area_m3_s_m2 === authoredRate) &&
    flows.some(row => row.id !== flow.id && row.method === "PerExteriorWallArea" && row.flow_per_exterior_area_m3_s_m2 === flow.flow_per_exterior_area_m3_s_m2));
}

/** 🔂️ Opens one fixture and checks the content it must bring. */
async function opens(context: Context, label: string, path: string, names: string[], notice: boolean, measure?: string): Promise<void> {
  if (notice) await clearOpeningAlert(context);
  const before = measure ? await tree(context) : "";
  const start = performance.now();
  const refused = await openFile(context, path);
  context.check(`${label} accepted by the file dialog`, !refused, refused ?? "");
  const [opened, received] = await Promise.all([
    holds(context, names).then(visible => {
      if (measure && !refused && visible && names.some(name => !before.includes(name))) {
        context.measure(measure, performance.now() - start, "ms");
      }
      return visible;
    }),
    notice ? receivedOpenings(context, "en") : null,
  ]);
  if (notice) context.check(`${label} notice`, received);
  context.check(`${label} opens`, opened, (await tree(context)).slice(0, 250));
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
  await opens(context, "IDF", idf, ["ZONE ONE", "Zn001:Wall001"], false, "IDF import to visible");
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
    await opens(context, label, path, [zone, "South Wall", "South Window West"], false,
      prefix === "" ? "native Energy JSON import to visible" : undefined);
  }
  await opens(context, "gbXML", gbxml, ["a-south", "South window"], true, "gbXML import to visible");
  await opens(context, "gbXML saved as xml", imperial, ["a-south", "South window"], true);
  const qualified = join(context.out, "qualified-two-rooms.gbxml");
  const originalXml = readFileSync(imperial, "utf8");
  writeFileSync(qualified, originalXml.replace("<gbXML ", '<building:gbXML xmlns:building="http://www.gbxml.org/schema" ').replace("</gbXML>", "</building:gbXML>"));
  await opens(context, "qualified gbXML", qualified, ["a-south", "South window"], true);
  for (const [label, orderMark, bigEndian] of [
    ["UTF-16LE gbXML", [0xff, 0xfe], false],
    ["UTF-16BE gbXML", [0xfe, 0xff], true],
  ] as const) {
    const encoded = Buffer.from(originalXml.replace("UTF-8", "UTF-16"), "utf16le");
    if (bigEndian) encoded.swap16();
    const path = join(context.out, bigEndian ? "two-rooms-be.gbxml" : "two-rooms-le.gbxml");
    writeFileSync(path, Buffer.concat([Buffer.from(orderMark), encoded]));
    await opens(context, label, path, ["a-south", "South window"], true);
  }

  const importedDoor = await until(() => doorInWorld(context), 30_000, 250);
  if (context.check("gbXML door appears in the 3D preview", importedDoor)) await context.shot("gbxml-door");
  const selectedDoor = importedDoor && await pick(context, `d${importedDoor.value}`, "door.name");
  const inspector = selectedDoor && await control(context, "door.name");
  const selectedInWorld = inspector && await until(async () => await doorInWorld(context, true) === importedDoor?.value, 15_000, 250);
  context.check("gbXML door selection reaches the matching inspector", inspector && selectedInWorld && (await inspector.innerText()).includes(fixture.doorName));

  const file = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: "JSON", option: true}]));
  const originalDoorDocument = file && JSON.parse(file.text);
  const retained = importedDoor && retainsImportedDoor(originalDoorDocument, importedDoor.value);
  context.check("native JSON keeps the imported door outline", retained);
  let restored = false;
  let sameDoor = false;
  if (retained && file && importedDoor && await example(context, /bestest[ -]?600\b/iu) !== null && await holds(context, ["South Window West"])) {
    const refused = await openFile(context, file.path);
    restored = !refused && Boolean(await until(async () => await doorInWorld(context) === importedDoor.value, 30_000, 250));
    if (restored) {
      const reopened = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: "JSON", option: true}]));
      sameDoor = !!reopened && sameImportedDoor(originalDoorDocument, JSON.parse(reopened.text), importedDoor.value);
    }
  }
  context.check("native JSON restores the same door preview", restored);
  context.check("native JSON preserves ordered door geometry and references after reopening", sameDoor);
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
  const foreignJson = join(context.out, "foreign-wrapper.json");
  writeFileSync(foreignJson, JSON.stringify({
    schema: "energy.model.example", model: nativeModel, referencedModel: null, weatherLink: null, portableWeather: null,
    Building: {"Unrelated building": {}},
  }));
  const jsonLaw = JSON.parse(readFileSync(energyModel("editor", "tests", "natural-file-law", "native-json-refusal.json"), "utf8")) as {
    labels: Record<string, Record<"en" | "de", string>>;
    cases: {id: string; text: string; code: string}[];
  };
  const jsonRefusals = ["duplicate fields", "incomplete model", "foreign array", "foreign object"].map(id => {
    const row = jsonLaw.cases.find(item => item.id === id);
    if (!row) throw Error("Missing JSON refusal fixture " + id);
    const path = join(context.out, "json-" + id.replaceAll(" ", "-") + ".json");
    writeFileSync(path, row.text);
    return {...row, path};
  });
  const foreignJsonCode = "energy.import.not-energy-json";
  const foreignJsonAlert = context.page.locator(`[data-semio-transient-notice][data-notice-code="${foreignJsonCode}"]`);
  const malformedPath = join(context.out, "invalid-building.gbxml");
  writeFileSync(malformedPath, malformed.xml);
  const malformedAlert = context.page.locator(`[data-semio-transient-notice][data-notice-code="${malformedCode}"]`);
  const omittedOpening = join(context.out, "gbxml-omitted-opening.gbxml");
  const {energyPlus, convertedDoor} = JSON.parse(readFileSync(energyModel("editor", "tests", "natural-file-law", "opening-receipt.json"), "utf8")) as {
    energyPlus: EnergyPlusOpening; convertedDoor: ConvertedGbxmlDoor;
  };
  writeFileSync(omittedOpening, withOmittedGbxmlOpening(withConvertedGbxmlDoor(originalXml, convertedDoor)));
  const omittedEpjson = join(context.out, "epjson-omitted-opening.epjson");
  const omittedIdf = join(context.out, "idf-omitted-opening.idf");
  writeFileSync(omittedEpjson, withOmittedEpjsonDoor(readFileSync(epjson, "utf8"), energyPlus));
  writeFileSync(omittedIdf, withOmittedIdfDoor(readFileSync(idf, "utf8"), energyPlus));
  const airflowLaw = JSON.parse(readFileSync(energyModel("editor", "tests", "natural-file-law", "airflow-receipt.json"), "utf8")) as {
    infiltrationKind: string;
    baselineName: string;
    wallName: string;
    wallAcceptedName: string;
    wallSpace: string;
    allName: string;
    invalidName: string;
    invalidRate: number;
    wallMethod: string;
    allMethod: string;
    rate: number;
    reason: Record<"en" | "de", string>;
    invalidReason: Record<"en" | "de", string>;
  };
  const airflowPath = join(context.out, "airflow-bases.epjson");
  const airflowInput = JSON.parse(readFileSync(epjson, "utf8"));
  const baselineAirflow = airflowInput[airflowLaw.infiltrationKind][airflowLaw.baselineName];
  const airflowObject = (method: string) => ({
    ...baselineAirflow, design_flow_rate_calculation_method: method,
    flow_rate_per_exterior_surface_area: airflowLaw.rate,
  });
  airflowInput[airflowLaw.infiltrationKind] = {
    [airflowLaw.wallName]: {...airflowObject(airflowLaw.wallMethod), zone_or_zonelist_or_space_or_spacelist_name: airflowLaw.wallSpace},
    [airflowLaw.wallAcceptedName]: airflowObject(airflowLaw.wallMethod),
    [airflowLaw.allName]: airflowObject(airflowLaw.allMethod),
    [airflowLaw.invalidName]: {...airflowObject(airflowLaw.allMethod), flow_rate_per_exterior_surface_area: airflowLaw.invalidRate},
  };
  airflowInput.Space = {...airflowInput.Space, [airflowLaw.wallSpace]: {zone_name: baselineAirflow.zone_or_zonelist_or_space_or_spacelist_name}};
  writeFileSync(airflowPath, JSON.stringify(airflowInput));
  const airflowAlert = context.page.locator('[data-semio-transient-notice][data-notice-code="energy.import.report"], [data-semio-transient-notice][data-notice-code="energy.import.openings"]').filter({hasText: airflowLaw.wallName}).last();
  for (const locale of ["en", "de"] as const) {
    if (!await language(context, locale) ||
        !await until(async () => await context.page.locator("html").getAttribute("lang") === locale, 10_000, 250)) {
      throw Error("Could not select language for the gbXML refusal check: " + locale);
    }
    for (const [format, path, retained] of [
      ["epJSON", omittedEpjson, [energyPlus.epjsonHost, energyPlus.epjsonOpening]],
      ["IDF", omittedIdf, ["ZONE ONE", energyPlus.idfHost]],
    ] as const) {
      await clearOpeningAlert(context);
      const refused = await openFile(context, path);
      context.check(`${locale}: ${format} names and counts the skipped door`,
        !refused && await receivedOpenings(context, locale, energyPlus.omittedName));
      context.check(`${locale}: ${format} keeps supported geometry after skipping a door`,
        await holds(context, [...retained]) && !(await tree(context)).includes(energyPlus.omittedName));
    }
    if (await airflowAlert.isVisible()) await airflowAlert.getByRole("button").last().click({timeout: 5000});
    await airflowAlert.waitFor({state: "hidden", timeout: 5000});
    const airflowRefusal = await openFile(context, airflowPath);
    const airflowWarning = airflowAlert.filter({hasText: airflowLaw.reason[locale]}).filter({hasText: airflowLaw.wallMethod});
    const airflowReceived = !airflowRefusal && await airflowWarning.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false);
    const wallOmitted = context.check(`${locale}: space-targeted wall-only infiltration warns that it was skipped`, airflowReceived);
    const invalidWarning = airflowAlert.filter({hasText: airflowLaw.invalidName}).filter({hasText: airflowLaw.invalidReason[locale]});
    const invalidOmitted = context.check(`${locale}: negative infiltration warns that it was skipped`,
      !airflowRefusal && await invalidWarning.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
    if (wallOmitted && invalidOmitted &&
        context.check(`${locale}: supported geometry still opens with the airflow warning`, await holds(context, ["South Wall", "South Window West"]))) {
      const flows = await savedInfiltrations(context);
      const all = flows?.find(flow => flow.method === "PerExteriorArea");
      if (context.check(`${locale}: model keeps exactly the supported wall and exterior-area airflows`,
        flows?.length === 2 && all?.flow_per_exterior_area_m3_s_m2 === airflowLaw.rate &&
          flows.some(flow => flow.method === "PerExteriorWallArea" && flow.flow_per_exterior_area_m3_s_m2 === airflowLaw.rate)) && all) {
        await editWallInfiltration(context, locale, all);
      }
    }
    await clearOpeningAlert(context);
    const omissionRefusal = await openFile(context, omittedOpening);
    context.check(`${locale}: gbXML names and counts the skipped opening and converted glazed door`,
      !omissionRefusal && await receivedOpenings(context, locale, fixture.omittedOpening.name, convertedDoor.name));
    context.check(`${locale}: gbXML keeps supported openings after skipping an opening`,
      await holds(context, ["a-south", convertedDoor.name]) &&
      !!await until(() => doorInWorld(context), 30_000, 250) && !(await tree(context)).includes(fixture.omittedOpening.name));
    if (await malformedAlert.isVisible()) await malformedAlert.getByRole("button").last().click({timeout: 5000});
    await malformedAlert.waitFor({state: "hidden", timeout: 5000});
    if (!await holds(context, ["a-south", convertedDoor.name])) throw Error("The authored gbXML model is missing before the refusal check");
    const model = await tree(context);
    const refusal = await openFile(context, malformedPath);
    context.check(`${locale}: malformed gbXML accepted by the file dialog`, !refusal, refusal ?? "");
    const localized = malformedAlert.filter({hasText: malformedLaw.labels[malformedCode][locale]});
    context.check(`${locale}: malformed gbXML refusal is localized`, await localized.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
    context.check(`${locale}: malformed gbXML leaves model intact`, await tree(context) === model);
    if (await foreignJsonAlert.isVisible()) await foreignJsonAlert.getByRole("button").last().click({timeout: 5000});
    await foreignJsonAlert.waitFor({state: "hidden", timeout: 5000});
    const rejectedJson = await openFile(context, foreignJson);
    const typedJson = foreignJsonAlert.filter({hasText: jsonLaw.labels[foreignJsonCode]![locale]});
    context.check(`${locale}: foreign native JSON is refused with its own notice`, !rejectedJson && await typedJson.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
    context.check(`${locale}: foreign native JSON leaves the current model intact`, await tree(context) === model);
    for (const row of jsonRefusals) {
      const current = context.page.locator(`[data-semio-transient-notice][data-notice-code="${row.code}"]`);
      if (await current.isVisible()) await current.getByRole("button").last().click({timeout: 5000});
      await current.waitFor({state: "hidden", timeout: 5000});
      const rejected = await openFile(context, row.path);
      const message = current.filter({hasText: jsonLaw.labels[row.code]![locale]});
      context.check(`${locale}: JSON ${row.id} shows its localized refusal`,
        !rejected && await message.waitFor({state: "visible", timeout: 20_000}).then(() => true, () => false));
      context.check(`${locale}: JSON ${row.id} leaves the current model intact`, await tree(context) === model);
    }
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
