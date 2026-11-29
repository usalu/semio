import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { renderCatalogFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { publishCatalogFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { registryCatalogInputView } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { TAXONOMY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { specificCatalogPublicationV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";

/** 🗂️ Native catalog generator: runs the `s-dev` catalog `generate` projection without the script-process envelope, writing `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`.
 * Owners with an invalid or stale descriptor are withheld and reported, not fatal.
 * Usage: `bun native-generate-catalog.ts` from the workspace root.
 * @see ../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts */
const repoRoot = process.cwd();
const publication = specificCatalogPublicationV1(path => readFileSync(resolve(repoRoot, path), "utf8"));
const { files, entries, playgrounds, diagnostics } = renderCatalogFiles(repoRoot, registryCatalogInputView(repoRoot, TAXONOMY), "exclude", publication);
publishCatalogFilesV1(join(repoRoot, publication.outputRoot), files);
console.log(`catalog: ${entries.length} plugin crates, ${playgrounds.length} playgrounds, ${diagnostics.length} withheld -> ${publication.outputRoot}`);
for (const row of diagnostics) console.log(`  withheld ${row.pluginId}`);
