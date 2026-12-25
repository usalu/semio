/** 📤️ Publishes a finished lowpoly bundle with the static site module, as its `publish` command does. Usage: bun lowpoly-publish.ts <private copy> <bundle> <destination> */
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
const [copy, buildOutput, destination] = process.argv.slice(2) as [string, string, string];
const dev = join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"), siteFile = join(copy, "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🌐️site/🔣️.json");
const { publishSiteV1 } = await import(join(dev, "🌐️site/📤️publication/🟦️.ts"));
const report = await publishSiteV1({ buildOutput, siteRoot: dirname(siteFile), site: JSON.parse(await readFile(siteFile, "utf8")), destination });
console.log(`Published ${report.files.length} files, ${report.totalBytes} bytes, to ${destination}: ${report.written.length} written, ${report.removed.length} removed, ${report.unchanged.length} unchanged; largest ${Math.max(...report.files.map((file: { bytes: number }) => file.bytes))} bytes`);
