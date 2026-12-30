/** 🔎️ Applies the canonical static-site release rules to the packed Remodel checkout. */
import { createHash } from "node:crypto";
import { lstat, readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { gunzipSync } from "node:zlib";
import { staticSiteFindings } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import rules from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📏️rules/🔣️.json" with { type: "json" };

const [site, report] = process.argv.slice(2);
if (!site || !report || process.argv.length !== 4) throw Error("usage: audit-remodel-pages.ts <site> <report>");
const root = resolve(site), findings: { path: string; kind: string }[] = [], paths = new Set<string>();
const inventory: { path: string; bytes: number; sha256: string }[] = [];
let totalBytes = 0;
const note = (path: string, kind: string) => findings.push({ path, kind });
const inspect = (path: string, body: Uint8Array) => {
  for (const match of staticSiteFindings(body)) note(path, match.split(": ", 1)[0]!);
};
const digest = (body: Uint8Array) => createHash("sha256").update(body).digest("hex");

async function visit(directory: string, prefix: string) {
  for (const name of (await readdir(directory)).sort()) {
    if (!prefix && name === ".git") continue;
    const file = join(directory, name), relative = prefix + name, facts = await lstat(file);
    if (facts.isDirectory()) { await visit(file, relative + "/"); continue; }
    if (!facts.isFile()) { note(relative, "not-a-regular-file"); continue; }
    paths.add(relative);
    totalBytes += facts.size;
    if (file.length > rules.maximumPathUnits) note(relative, "path-size");
    if (facts.size >= rules.maximumFileBytes) { note(relative, "file-size"); continue; }
    const content = await readFile(file);
    inventory.push({ path: relative, bytes: content.length, sha256: digest(content) });
    inspect(relative, Buffer.from(relative));
    inspect(relative, content);
    if (relative.endsWith(".wasm.gz.bin")) {
      try { inspect(relative, gunzipSync(content, { maxOutputLength: rules.maximumTotalBytes })); }
      catch { note(relative, "compressed-core"); }
    }
  }
}

await visit(root, "");
if (totalBytes >= rules.maximumTotalBytes) note(".", "site-size");
const manifestPath = "🧾️packed.json";
if (!paths.has(manifestPath)) throw Error("packed manifest is missing");
const manifest: { files: Array<{ path: string; bytes: number; sha256: string; parts: Array<{ path: string; bytes: number; sha256: string }> }> } = JSON.parse(await readFile(join(root, manifestPath), "utf8"));
for (const file of manifest.files) {
  const parts: Buffer[] = [];
  for (const part of file.parts) {
    if (!paths.has(part.path)) { note(file.path, "missing-part"); continue; }
    const body = await readFile(join(root, part.path));
    if (body.length !== part.bytes || digest(body) !== part.sha256) note(part.path, "part-identity");
    parts.push(body);
  }
  try {
    const body = gunzipSync(Buffer.concat(parts), { maxOutputLength: rules.maximumTotalBytes });
    if (body.length !== file.bytes || digest(body) !== file.sha256) note(file.path, "core-identity");
    inspect(file.path, body);
  } catch { note(file.path, "compressed-core"); }
}
const coreName = "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm";
const core = manifest.files.filter(row => row.path === coreName || row.path === coreName + ".gz.bin");
if (core.length !== 1) note(coreName, "core-inventory");
const expected = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
if (expected !== undefined && core[0]?.sha256 !== expected) note(coreName, "unexpected-native-core");
const summary = { root, files: paths.size, totalBytes, packedFiles: manifest.files.length, coreSha256: core[0]?.sha256, findings, inventory };
await Bun.write(report, JSON.stringify(summary, null, 2) + "\n");
console.log(JSON.stringify({ files: summary.files, totalBytes, packedFiles: summary.packedFiles, findings: findings.length }));
process.exitCode = findings.length ? 1 : 0;
