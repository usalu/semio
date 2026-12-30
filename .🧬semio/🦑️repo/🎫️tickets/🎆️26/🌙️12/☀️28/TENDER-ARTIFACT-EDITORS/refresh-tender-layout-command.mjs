import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { decodePackValue, encodePackValue, packValueToExactJson } from "@semio-tech/framework/packs";

const owner = new URL("../../../../../../../🌎️hub/🧩️compositions/📑️tender/🧩️component/", import.meta.url);
const jsonFile = new URL("🔣️.json", owner);
const packFile = new URL("🛂️.descriptor.semio", owner);
const original = await readFile(packFile);
const record = decodePackValue(original);
assert.ok(Buffer.from(encodePackValue(record)).equals(original));
assert.deepEqual(packValueToExactJson(record), JSON.parse(await readFile(jsonFile, "utf8")));

const label = (en, de) => ({ native: { de, en }, reuse: { de, en } });
const editors = record.manifest.apps.filter(({ role }) => role === "editor");
assert.equal(editors.length, 12);
for (const app of editors) {
  const template = app.commands.find(({ id }) => id === "exportTenderCopy");
  const format = template.args.find(({ id }) => id === "format");
  const options = [
    { value: "layoutEn", label: label("English", "Englisch") },
    { value: "layoutDe", label: label("German", "Deutsch") },
    { value: "layoutDeCh", label: label("German (Switzerland)", "Deutsch (Schweiz)") },
    { value: "layoutDeAt", label: label("German (Austria)", "Deutsch (Österreich)") },
  ];
  assert.ok(options.every(({ value }) => format.schema.options.some(row => row.value === value)));
  const command = {
    ...template,
    id: "openTenderLayout",
    iconId: "folder-open",
    label: label("Open tender in Layout", "LV in Layout öffnen"),
    args: [
      { ...format, label: label("Document language", "Dokumentsprache"), schema: { ...format.schema, options } },
      {
        default: false,
        description: label(
          "The original file travels with the Layout document and with any editable copy attached to a PDF.",
          "Die Originaldatei wird im Layout-Dokument und in einer an ein PDF angehängten bearbeitbaren Kopie mitgegeben.",
        ),
        id: "includeOriginal",
        label: label("Include original imported file if available", "Ursprüngliche Importdatei einschließen, falls vorhanden"),
        required: false,
        schema: { kind: "boolean" },
      },
    ],
    semantics: { ...template.semantics, description: label(
      "Open an editable Layout document based on this tender revision.",
      "Ein bearbeitbares Layout-Dokument aus dieser LV-Revision öffnen.",
    ) },
  };
  const pdfCommand = {
    ...command,
    id: "exportTenderPdf",
    iconId: "download",
    label: label("Export tender PDF", "LV als PDF exportieren"),
    args: [
      command.args[0],
      {
        default: "print",
        description: label(
          "A source attachment includes the entire editable bill. The original-file option also includes the retained import.",
          "Der Quellanhang enthält das gesamte bearbeitbare Leistungsverzeichnis. Die Option mit Originaldatei gibt zusätzlich den hinterlegten Import weiter.",
        ),
        id: "source",
        label: label("Attach source", "Quelle anhängen"),
        required: false,
        schema: {
          kind: "string",
          options: [
            { value: "print", label: label("None", "Keine") },
            { value: "editable", label: label("Editable Layout", "Bearbeitbares Layout") },
            { value: "editableWithOriginal", label: label(
              "Editable Layout with original imported file if available",
              "Bearbeitbares Layout mit ursprünglicher Importdatei, falls vorhanden",
            ) },
          ],
        },
      },
    ],
    semantics: { ...template.semantics, description: label(
      "Download the current tender as a PDF and choose whether to include its editable source.",
      "Das aktuelle Leistungsverzeichnis als PDF herunterladen und bei Bedarf die bearbeitbare Quelle anhängen.",
    ) },
  };
  app.commands = app.commands.filter(({ id }) => id !== command.id && id !== pdfCommand.id);
  const preceding = app.commands.findIndex(({ id }) => id === "applyTenderLayout");
  assert.ok(preceding >= 0);
  app.commands.splice(preceding + 1, 0, command, pdfCommand);
}

const updated = encodePackValue(record);
const json = JSON.stringify(packValueToExactJson(record), null, 2) + "\n";
assert.deepEqual(packValueToExactJson(decodePackValue(updated)), JSON.parse(json));
await writeFile(packFile, updated);
await writeFile(jsonFile, json);
