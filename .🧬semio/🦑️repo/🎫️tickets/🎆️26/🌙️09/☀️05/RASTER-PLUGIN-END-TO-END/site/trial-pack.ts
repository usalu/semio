/** 📦️ Packs a trial bundle and publishes it into a scratch copy of the Pages checkout without the smoke or release evidence: <bun> <this file> <dist> <scratch-checkout>, from the workspace root. */
import { copyFile, readFile, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd(), [distribution, target] = process.argv.slice(2).map((path) => resolve(path));
if (!distribution || !target || target.endsWith("image.semio-tech.com")) throw new Error("Provide the trial distribution and a scratch checkout");
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/";
const load = (path: string) => import(pathToFileURL(join(workspace, owner, path)).href, path.endsWith(".json") ? { with: { type: "json" } } : undefined);
const { publishStaticSite } = await load("🟦️.ts");
const { packStaticSite } = await load("📦️pack/🟦️.ts");
const site = (await load("🎛️sites/🔣️.json")).default.raster;
const signal = new AbortController().signal, packed = `${target}-packed`;
await packStaticSite({ source: distribution, out: packed, signal, progress: () => {} });
await copyFile(join(workspace, "LICENSE.md"), join(packed, "LICENSE.md"));
await writeFile(join(packed, "NOTICE.txt"), "Trial only: no license inventory.\n");
const image = await readFile(join(workspace, site.image));
const receipt = await publishStaticSite({ source: packed, target, site, image, signal, forbiddenWords: [userInfo().username], progress: () => {} });
console.log(JSON.stringify({ host: receipt.host, files: receipt.files.length, bytes: receipt.files.reduce((sum: number, file: { bytes: number }) => sum + file.bytes, 0), largest: Math.max(...receipt.files.map((file: { bytes: number }) => file.bytes)) }));
