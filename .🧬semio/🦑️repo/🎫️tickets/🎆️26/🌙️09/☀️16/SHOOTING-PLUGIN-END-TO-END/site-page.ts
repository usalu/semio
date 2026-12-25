/** 🚪️ Turns the built shell page into Shooting's editor page: the declared title and description, its icons and the
 * declaration that makes the shell leave out what needs a server. Usage: bun <this file> <copy> <site> */
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [copy, site] = process.argv.slice(2) as [string, string];
const { renderEditorPageV1, SITE_ICON_PATH, sitePicturePath } = await import(join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts"));
const declared = join(copy, "✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🌐️site/🔣️.json"), declaration = JSON.parse(readFileSync(declared, "utf8"));
for (const [path, name] of [[SITE_ICON_PATH, declaration.icon], [sitePicturePath("shooting"), declaration.editors[0].picture]]) {
  mkdirSync(dirname(join(site, path)), { recursive: true });
  copyFileSync(join(dirname(declared), name), join(site, path));
}
const page = join(site, "index.html");
writeFileSync(page, renderEditorPageV1(readFileSync(page, "utf8"), declaration, "shooting"));
console.log("editor page written");
