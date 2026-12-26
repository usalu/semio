/** 📏️ Reads the size limits of the editor from the constants of its sources, so that no page states a number typed by hand. */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const CONSTANTS = {
  EDIT_MAXIMUM_BYTES: "🧰️framework/🔨️modules/📡️replication/🆔️ids/🦀️.rs",
  DOCUMENT_ARCHIVE_MAXIMUM_BYTES: "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs",
  IMAGE_BYTES_BUDGET: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs",
  IMPORT_FIT_PIXELS: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs",
} as const;

export type Limits = Record<"documentMegabytes" | "imageMegabytes" | "importMegapixels", string>;

/** 🔢️ The value of one `pub const NAME: … = product and sum of integers and other listed constants;`. */
function value(root: string, name: keyof typeof CONSTANTS): number {
  const found = new RegExp(`const ${name}: \\w+ = ([^;]+);`, "u").exec(readFileSync(join(root, CONSTANTS[name]), "utf8"));
  if (!found) throw new Error(`No constant ${name} in ${CONSTANTS[name]}`);
  const expression = found[1]!.replace(/(?:\w+::)*([A-Z][A-Z0-9_]+)/gu, (_, other: string) => String(value(root, other as keyof typeof CONSTANTS))).replaceAll("_", "");
  if (!/^[\d\s+*/()-]+$/u.test(expression)) throw new Error(`Constant ${name} is not plain arithmetic: ${found[1]}`);
  return Number(new Function(`return ${expression}`)());
}

export function limits(root: string): Limits {
  const mebibytes = (bytes: number) => String(Math.floor(bytes / 1024 / 1024));
  return { documentMegabytes: mebibytes(value(root, "DOCUMENT_ARCHIVE_MAXIMUM_BYTES")), imageMegabytes: mebibytes(value(root, "IMAGE_BYTES_BUDGET")), importMegapixels: (value(root, "IMPORT_FIT_PIXELS") / 1e6).toFixed(1) };
}

/** 🗣️ What a visitor should know, one list per language. */
export function visitorNotes({ documentMegabytes, imageMegabytes, importMegapixels }: Limits): Record<"en" | "de", string[]> {
  const german = importMegapixels.replace(".", ",");
  return {
    en: [
      "Work is saved only in this browser, on this device. Nothing is uploaded and nothing can be shared.",
      "Only the document worked on last comes back after a reload; there is no document list yet. Export Document saves a copy, Import Document opens it again.",
      "Use one tab at a time; a second tab waits until the first is closed.",
      `A photo above ${importMegapixels} megapixels is scaled down on import.`,
      `A document may take ${documentMegabytes} MiB, of which pictures may take ${imageMegabytes} MiB: room for about two large photos. Phones allow less.`,
      "Large filters take a while.",
      "Needs a current browser with WebGPU, at least Chrome or Edge 137, Firefox 153 or Safari 27, and several GB of free memory.",
      "Clearing browsing data, private windows or a full disk can remove the work.",
    ],
    de: [
      "Die Arbeit wird nur in diesem Browser auf diesem Gerät gespeichert. Nichts wird hochgeladen und nichts kann geteilt werden.",
      "Nach dem Neuladen kommt nur das zuletzt bearbeitete Dokument zurück; eine Dokumentliste gibt es noch nicht. Dokument exportieren sichert eine Kopie, Dokument importieren öffnet sie wieder.",
      "Nur ein Tab zur selben Zeit; ein zweiter wartet, bis der erste geschlossen ist.",
      `Ein Foto über ${german} Megapixel wird beim Import verkleinert.`,
      `Ein Dokument darf ${documentMegabytes} MiB belegen, davon Bilder ${imageMegabytes} MiB: Platz für etwa zwei große Fotos. Telefone erlauben weniger.`,
      "Große Filter brauchen eine Weile.",
      "Nötig ist ein aktueller Browser mit WebGPU, mindestens Chrome oder Edge 137, Firefox 153 oder Safari 27, und mehrere GB freier Speicher.",
      "Das Löschen der Browserdaten, private Fenster oder ein voller Speicher können die Arbeit entfernen.",
    ],
  };
}

/** 📄️ The static limits page, English then German. */
export function limitsPage(notes: Record<"en" | "de", string[]>, title: string): string {
  const escape = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
  const section = (language: "en" | "de", heading: string, back: string) =>
    `<section lang="${language}"><h2>${heading}</h2><ul>${notes[language].map((line) => `<li>${escape(line)}</li>`).join("")}</ul><p><a href="/">${back}</a></p></section>`;
  return `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${escape(title)} · Limits · Grenzen</title><link rel="icon" type="image/svg+xml" href="/semio-icon.svg"><style>:root{color-scheme:light dark}body{font:16px/1.5 system-ui,sans-serif;max-width:40rem;margin:2rem auto;padding:0 1rem}</style></head><body><main>${section("en", "Limits", "Open the editor")}${section("de", "Grenzen", "Editor öffnen")}</main></body></html>\n`;
}
