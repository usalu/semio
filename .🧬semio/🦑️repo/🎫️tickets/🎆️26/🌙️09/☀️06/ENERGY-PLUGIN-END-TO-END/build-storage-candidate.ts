/** 🧰️ Builds the current storage worker against the installed Pages release. */
import {mkdirSync, readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {writeStaticSiteStorageWorker} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
const [site, output] = process.argv.slice(2);
if (!site || !output) throw Error("Expected installed site and output folder");
mkdirSync(output, {recursive: true});
await writeStaticSiteStorageWorker(resolve(output), JSON.parse(readFileSync(join(site, "release.json"), "utf8")), readFileSync(join(site, "index.html"), "utf8"));
