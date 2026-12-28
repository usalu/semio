/** 🔏️ Puts another LICENSES.txt into a staged site and renews its digest and the site version. Usage: node relicense.mjs <site> <LICENSES.txt> <output-folder> — writes only the three changed files. */
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [site, licences, output] = process.argv.slice(2), digest = bytes => createHash("sha256").update(bytes).digest("hex");
const release = JSON.parse(readFileSync(join(site, "semio-release.json"), "utf8"));
if (digest(JSON.stringify([release.kind, release.files])) !== release.version) throw new Error("the version of this site is not the digest of its file list");
const row = release.files.find(one => one.path === "LICENSES.txt"), body = readFileSync(licences), before = JSON.stringify(row), old = release.version;
Object.assign(row, { bytes: body.length, sha256: digest(body) });
const after = JSON.stringify(row), next = digest(JSON.stringify([release.kind, release.files]));
mkdirSync(output, { recursive: true });
for (const name of ["semio-release.json", "semio-offline.js"]) {
  let text = readFileSync(join(site, name), "utf8");
  const compact = name === "semio-release.json" && !text.includes(before);
  if (compact) text = text.replace(new RegExp(`("path":\\s*"LICENSES\\.txt",\\s*"bytes":\\s*)\\d+(,\\s*"sha256":\\s*")[0-9a-f]{64}`, "u"), `$1${row.bytes}$2${row.sha256}`);
  else text = text.split(before).join(after);
  if (!text.includes(row.sha256) || !text.includes(old)) throw new Error(`${name} does not carry the digest and the version as expected`);
  writeFileSync(join(output, name), text.split(old).join(next));
}
if (join(output, "LICENSES.txt") !== licences) copyFileSync(licences, join(output, "LICENSES.txt"));
console.log(`[relicense] version ${old.slice(0, 16)} -> ${next.slice(0, 16)}, LICENSES.txt ${body.length} bytes`);
