// Publishes a finished Vite build of the wfc playground as the static site, without the graph service: the code of
// `OS/🧑‍💻dev/🌐️site/📜️script.ts`, called directly. Run: node <this file> <checkout> <build output> <destination> [--dry-run]
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [checkout, build, destination] = process.argv.slice(2, 5).map((value) => resolve(value));
const load = (path: string) => import(pathToFileURL(join(checkout!, path)).href);
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const { publishSiteV1 } = await load(`${os}/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts`);
const { packStaticSite } = await load(`${os}/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts`);
const siteFile = join(checkout!, "✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json");
let reported = "";
const report = await publishSiteV1({
  buildOutput: build,
  siteRoot: dirname(siteFile),
  site: JSON.parse(await readFile(siteFile, "utf8")),
  destination,
  dryRun: process.argv.includes("--dry-run"),
  pack: (folder: string, signal?: AbortSignal) =>
    packStaticSite(folder, {
      signal,
      progress: ({ file, doneBytes, totalBytes }: { file: string; doneBytes: number; totalBytes: number }) => {
        const step = `packing ${file} ${Math.floor((doneBytes / totalBytes) * 10) * 10} %`;
        if (step !== reported) console.log((reported = step));
      },
    }),
});
console.log(`${report.files.length} files, ${report.totalBytes} bytes: ${report.written.length} written, ${report.removed.length} removed, ${report.unchanged.length} unchanged`);
const largest = report.files.reduce((found: { path: string; bytes: number }, file: { path: string; bytes: number }) => (file.bytes > found.bytes ? file : found));
console.log(`largest file: ${largest.path} (${largest.bytes} bytes)`);
