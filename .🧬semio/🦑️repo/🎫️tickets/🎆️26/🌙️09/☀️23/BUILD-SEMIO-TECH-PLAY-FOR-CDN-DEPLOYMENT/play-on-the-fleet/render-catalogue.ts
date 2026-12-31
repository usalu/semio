import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { renderCatalogFiles } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { specificCatalogPublicationV1 } from "../../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";

/** 📇️ Renders the plug-in catalogue from the descriptors of this checkout into the folder given as argument, without touching the generated files of the checkout. With STALE_DIAGNOSIS=on it writes no catalogue, only the reason for every descriptor that a release refuses. */
const root = resolve(import.meta.dir, "../../../../../../../.."), out = process.argv[2]!, publication = specificCatalogPublicationV1(path => readFileSync(join(root, path), "utf8"));
const mode = process.env.STALE_DIAGNOSIS === "on" ? "exclude" : "refuse", rendered = renderCatalogFiles(root, undefined, mode, publication);
const files = mode === "exclude" ? [["diagnosis.json", JSON.stringify(rendered.diagnostics, null, 1)] as const] : Object.entries(rendered.files as Record<string, string>);
for (const [name, text] of files) { mkdirSync(dirname(join(out, name)), { recursive: true }); writeFileSync(join(out, name), text); }
console.log(files.length, "files in", out);
