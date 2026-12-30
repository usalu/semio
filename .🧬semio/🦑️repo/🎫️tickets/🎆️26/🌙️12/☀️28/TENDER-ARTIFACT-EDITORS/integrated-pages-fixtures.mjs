import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const workspace = new URL("../../../../../../../", import.meta.url);
const tender = new URL("✏️s/🔌️plugins/📑️tender/", workspace);
const exchange = new URL("🗿️artifacts/🧪️exchange/", tender);
const hub = new URL("🌎️hub/🧩️compositions/📑️tender/", workspace);
const { validate } = await import(new URL("model.ts", tender));
const { writeGaeb, readGaeb } = await import(new URL("formats/gaeb.ts", tender));
const { writeOrder, readOrder } = await import(new URL("formats/gaeb-order.ts", tender));
const { parseTree } = await import(new URL("formats/tree.ts", tender));
const { writeCrbx, readCrbx } = await import(new URL("formats/sia-archive.ts", tender));
const { writeSiaSet } = await import(new URL("formats/sia-set.ts", tender));

const json = async (name, root) => JSON.parse(await readFile(new URL(name, root), "utf8"));
export const warnings = (await json("🗿️artifacts/tendering/🧪️tests/commercial.json", tender)).warnings;

async function expected(model) {
  return json(model + ".expected.json", exchange);
}

function sample(model, app, extension, document, bytes) {
  return { file: model + extension, app, extension, expected: document, bytes: Buffer.from(bytes) };
}

export async function editorSamples() {
  const gaeb = "gaeb-basic";
  const standard = validate(await expected(gaeb));
  const options = await json("🧪️tests/gaeb-native.json", hub);
  const date = standard.date;
  const contractor = { name: "Alpine Works", street: "Allee 2", postalCode: "8002", city: "Zürich", country: "CH" };
  const contract = { number: "AW-02", date, owner: { name: standard.client, street: "Platz 1", postalCode: "8001", city: "Zürich" }, contractor };
  const samples = [];
  for (const { phase, app, extension } of options.profiles) {
    const bill = phase === "83"
      ? { ...standard, tax: 0, items: standard.items.map(item => ({ ...item, price: 0, tax: undefined })) }
      : standard;
    const bytes = phase === "82" ? await readFile(new URL(gaeb + extension, exchange))
      : phase === "86" || phase === "87" ? writeOrder(bill, { ...contract, confirmation: phase === "87" ? true : undefined }, date)
      : writeGaeb(bill, phase, date, phase === "85" ? contractor : undefined);
    const parsed = parseTree(Buffer.from(bytes).toString("utf8"));
    assert.equal(readGaeb(parsed).title, bill.title);
    if (phase === "86" || phase === "87") {
      const order = readOrder(parsed);
      assert.equal(order.number, contract.number);
      assert.equal(order.confirmation === true, phase === "87");
    }
    samples.push(sample(gaeb, app, extension, bill, bytes));
  }

  const tendering = { ...standard, commercial: warnings };
  samples.push(sample(gaeb, "s.tender.tendering@1/*#editor", ".tendering", tendering, JSON.stringify(tendering)));
  const onorm = "onorm-basic";
  samples.push(sample(onorm, "s.tender.onorm@1/*#editor", ".onlv", await expected(onorm), await readFile(new URL(onorm + ".onlv", exchange))));
  const swiss = "sia-basic";
  const sia = validate(await expected(swiss));
  samples.push(sample(swiss, "s.tender.sia@1/e1s#editor", ".e1s", sia, await readFile(new URL(swiss + ".e1s", exchange))));
  const crbx = writeCrbx(sia);
  assert.equal((await readCrbx(crbx)).title, sia.title);
  samples.push(sample(swiss, "s.tender.sia@1/*#editor", ".crbx", sia, crbx));
  samples.push(sample(swiss, "s.tender.sia@1/set#editor", ".sia.zip", sia, writeSiaSet(sia)));
  return samples;
}

function defaults(command) {
  return Object.fromEntries(command.args.map(argument => [argument.id, argument.default]));
}

export function assertMountedEditors(apps, samples) {
  assert.deepEqual([...apps.values()].filter(app => app.role === "editor" && app.id.startsWith("s.tender.")).map(app => app.id).sort(), samples.map(sample => sample.app).sort());
  for (const { app, extension } of samples) {
    const definition = apps.get(app);
    assert.ok(definition, "Packed site is missing native app " + app);
    const byId = new Map(definition.commands.map(command => [command.id, command]));
    const opening = defaults(byId.get("openArtifactFile"));
    assert.equal(opening.extension, extension);
    assert.deepEqual(defaults(byId.get("saveArtifactFile")), opening);
    assert.deepEqual(defaults(byId.get("exportMediaFile")), {
      outputPort: "artifact:native",
      filename: "tender" + extension,
      mediaType: opening.mediaType,
      formatKind: opening.formatKind,
    });
    const copy = byId.get("exportTenderCopy").args.find(argument => argument.id === "format");
    assert.equal(copy.required, true);
    for (const format of ["tendering", "gaeb", "onorm", "e1s", "crbx", "siaSet"]) {
      assert.ok(copy.schema.options.some(option => option.value === format), app + " is missing " + format);
    }
    const layout = byId.get("openTenderLayout").args.find(argument => argument.id === "format");
    const pdf = byId.get("exportTenderPdf");
    assert.equal(layout.required, true);
    assert.deepEqual(pdf.args[0], layout);
    assert.equal(pdf.semantics.execution.interactiveJob, "migrated");
    const source = pdf.args.find(argument => argument.id === "source");
    assert.equal(source.default, "print");
    assert.deepEqual(source.schema.options.map(option => option.value), ["print", "editable", "editableWithOriginal"]);
    for (const locale of ["layoutEn", "layoutDe", "layoutDeCh", "layoutDeAt"]) {
      assert.ok(copy.schema.options.some(option => option.value === locale), app + " is missing " + locale);
      assert.ok(layout.schema.options.some(option => option.value === locale), app + " cannot open Layout in " + locale);
    }
  }
}

if (import.meta.main) {
  const descriptor = await json("🧩️component/🔣️.json", hub);
  const apps = new Map(descriptor.manifest.apps.map(app => [app.id, app]));
  const samples = await editorSamples();
  assertMountedEditors(apps, samples);
  console.log(samples.length + " native editor samples match their current descriptor");
}
