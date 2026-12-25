// Writes the wfc site over a fake editor build into a scratch folder, to look at the start page and the loading state without a build.
// Run from the checkout root: node <this file> <new scratch folder>
import { randomFillSync } from "node:crypto";
import { glob, mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const one = async (pattern: string): Promise<string> => (await Array.fromAsync(glob(pattern)))[0]!;
const root = resolve(process.argv[2]!), build = join(root, "build"), destination = join(root, "site");
const framework = await one("🧰️framework"), dev = await one(`${framework}/🛍️products/💻️os/🔨️modules/🧑*dev`);
const load = async (path: string) => import(pathToFileURL(resolve(path)).href);
const { publishSiteV1 } = await load(`${dev}/🌐️site/📤️publication/🟦️.ts`);
const { semioHostHtmlString } = await load(`${framework}/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts`);
const data = await one("✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site");
const put = async (path: string, content: string | Uint8Array): Promise<void> => {
  await mkdir(dirname(join(build, path)), { recursive: true });
  await writeFile(join(build, path), content);
};
await put("index.html", semioHostHtmlString({ title: "semio · os", entry: "/bundles/fake-editor.js" }));
await put("bundles/fake-editor.js", "export {};\n");
await put("fonts/anta/latin/regular.woff2", await readFile(await one(`${framework}/**/🔤️fonts/*anta/*latin/*/*.woff2`)));
await put("plugin-modules/wfc/wfc.core.wasm", randomFillSync(Buffer.alloc(48_800_000)));
const report = await publishSiteV1({ buildOutput: build, siteRoot: data, site: JSON.parse(await readFile(join(data, "🔣️.json"), "utf8")), destination });
console.log(report.files.length, report.totalBytes);
