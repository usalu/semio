/** 🧪️ Verifies the staged Pages files and serves those exact bytes for Forms journeys. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { holdStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const root = resolve(process.argv[2] ?? "../forms.semio-tech.com");
const {version, host, release, files} = JSON.parse(await readFile(join(root, ".static-site.json"), "utf8"));
if (version !== 1 || host !== "forms.semio-tech.com" || !/^[a-f0-9]{12}$/u.test(release) || !Array.isArray(files)) throw Error("Invalid Forms Pages receipt");
const actual = new Set<string>();
async function inventory(folder: string, prefix = ""): Promise<void> {
 for (const entry of await readdir(folder, {withFileTypes: true})) {
  const path = prefix + entry.name;
  if (!prefix && [".git", ".static-site.json", "CNAME", "README.md"].includes(path)) continue;
  if (entry.isDirectory()) await inventory(join(folder, entry.name), path + "/");
  else if (entry.isFile()) actual.add(path);
  else throw Error(`Unexpected file type: ${path}`);
 }
}
await inventory(root);
let bytes = 0;
for (const row of files) {
 const {path, sha256} = row;
 if (typeof path !== "string" || !actual.delete(path)) throw Error(`Missing or repeated path: ${path}`);
 const file = join(root, path), size = (await lstat(file)).size;
 const hash = createHash("sha256");
 for await (const chunk of createReadStream(file)) hash.update(chunk);
 if (size !== row.bytes || hash.digest("hex") !== sha256) throw Error(`Staged file differs from its receipt: ${path}`);
 bytes += size;
}
if (actual.size) throw Error(`Unlisted Pages files: ${[...actual].join(", ")}`);
if ((await readFile(join(root, "CNAME"), "utf8")).trim() !== host) throw Error("Forms CNAME mismatch");
console.log(`Verified Forms release ${release}: ${files.length} files, ${bytes} bytes`);
if (process.argv.includes("--serve")) {
 const controller = new AbortController();
 process.once("SIGINT", () => controller.abort());
 process.once("SIGTERM", () => controller.abort());
 await holdStaticSite(root, 0, controller.signal, origin => console.log(`FORMS_PAGES_ORIGIN ${origin}`));
}
