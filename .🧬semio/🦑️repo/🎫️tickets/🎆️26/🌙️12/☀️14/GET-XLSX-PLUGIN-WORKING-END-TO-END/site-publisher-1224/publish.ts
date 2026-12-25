/** 📤️ Publishes the XLSX build with the live publisher's functions, the steps of its `publish` script without the routed process invocation: `publish.ts <build> <destination> [--dry-run]`. */
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { loadDevContribution, resolveDevContributionFile } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { publishSiteV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { packStaticSite } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";

const [build, destination, flag] = process.argv.slice(2);
const workspace = "/Users/ueli/Documents/semio", declaration = "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json";
const contribution = loadDevContribution(workspace, { devContribution: declaration })!;
const siteFile = resolveDevContributionFile(workspace, contribution.site!, contribution.ownerRoot);
const site = JSON.parse(await readFile(siteFile, "utf8"));
const controller = new AbortController(), stop = (): void => controller.abort();
process.once("SIGINT", stop); process.once("SIGTERM", stop);
let reported = "";
const pack = (folder: string, signal?: AbortSignal) => packStaticSite(folder, { signal, progress: ({ file, doneBytes, totalBytes }) => {
  const step = `packing ${file} ${Math.floor((doneBytes / totalBytes) * 10) * 10} %`;
  if (step !== reported) console.log((reported = step));
} });
const report = await publishSiteV1({ buildOutput: resolve(build!), siteRoot: dirname(siteFile), site, destination: resolve(destination!), dryRun: flag === "--dry-run", pack, signal: controller.signal, progress: (path, completed, total) => console.log(`${completed}/${total} ${path}`) });
console.log(`${report.dryRun ? "Would publish" : "Published"} ${report.files.length} files, ${report.totalBytes} bytes: ${report.written.length} written, ${report.removed.length} removed, ${report.unchanged.length} unchanged`);
console.log("largest", JSON.stringify([...report.files].sort((a, b) => b.bytes - a.bytes).slice(0, 8)));
