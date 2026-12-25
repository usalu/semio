/** 🗜️ Splits the component cores of the bundled site into verified gzip parts that the loader fetches, retries and keeps. Usage: bun <this file> <copy> <site> */
import { join } from "node:path";

const [copy, site] = process.argv.slice(2) as [string, string];
const { packStaticSite } = await import(join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts"));
const files = await packStaticSite(site);
for (const file of files.filter(({ path }: { path: string }) => /\.gz\.\d+$/u.test(path))) console.log(file.bytes, file.path);
