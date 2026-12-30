import { createHash } from "node:crypto";
import { copyFile, lstat, mkdir, readFile, readdir, realpath, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import {
  assertStaticSiteInstallationPathsV1,
  installPreparedStaticSiteV1,
  prepareStaticSiteInstallationV1,
  recoverStaticSite,
  withStaticSitePublicationLockV1,
} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";

type Asset = { path: string; bytes: number; sha256: string };
type Manifest = { version: 1; site: string; bytes: number; files: Asset[] };

const manifestName = "semio-site.json";
const reserved = new Set([".git", "cname", "readme.md", manifestName]);
const documents = new Set(["index.html", "404.html", "service-worker.js"]);
const maximum = 95_000_000;
const digest = (data: Uint8Array | string) => createHash("sha256").update(data).digest("hex");
const facts = (file: string) => lstat(file).catch((error: NodeJS.ErrnoException) => {
  if (error.code === "ENOENT") return undefined;
  throw error;
});

function inventory(bytes: Uint8Array, root: string): Manifest {
  const manifest: Manifest = JSON.parse(new TextDecoder().decode(bytes));
  if (manifest.version !== 1 || !Array.isArray(manifest.files) || !/^[a-f0-9]{16}$/u.test(manifest.site)) {
    throw new Error("Invalid release inventory");
  }
  const names = new Set<string>();
  for (const row of manifest.files) {
    const segments = row.path.split("/");
    const name = row.path.normalize("NFC").toLowerCase();
    if (segments.some(part => !part || part === "." || part === ".." || part.includes("\\") || part.includes(":"))
      || reserved.has(segments[0]!.toLowerCase()) || names.has(name)
      || !Number.isSafeInteger(row.bytes) || row.bytes < 0 || row.bytes > maximum
      || !/^[a-f0-9]{64}$/u.test(row.sha256)
      || join(root, row.path).length > 256) {
      throw new Error(`Invalid Pages asset: ${row.path}`);
    }
    names.add(name);
  }
  for (const required of [...documents, ".nojekyll"]) {
    if (!names.has(required)) throw new Error(`The Pages release lacks ${required}`);
  }
  if (manifest.files.reduce((total, row) => total + row.bytes, 0) !== manifest.bytes) {
    throw new Error("Release byte total differs from its inventory");
  }
  return manifest;
}

async function proveFile(root: string, row: Asset) {
  const bytes = await readFile(join(root, row.path));
  if (bytes.length !== row.bytes || digest(bytes) !== row.sha256) throw new Error(`Release digest differs for ${row.path}`);
}

async function prove(root: string, rows: Asset[]) {
  const pending = new Set(rows.map(row => row.path));
  async function visit(relative: string) {
    for (const entry of await readdir(join(root, relative), { withFileTypes: true })) {
      if (!relative && reserved.has(entry.name.toLowerCase())) continue;
      const path = relative ? `${relative}/${entry.name}` : entry.name;
      if (entry.isDirectory()) await visit(path);
      else if (!entry.isFile() || !pending.delete(path)) throw new Error(`Unexpected file ${path}`);
    }
  }
  await visit("");
  if (pending.size) throw new Error(`Missing release files: ${Array.from(pending).join(", ")}`);
  for (const row of rows) await proveFile(root, row);
}

const [input, destination, manifestPin, ...extra] = process.argv.slice(2);
const expectedManifest = /^--manifest-sha256=([a-f0-9]{64})$/u.exec(manifestPin ?? "")?.[1];
if (!input || !destination || extra.length || (manifestPin && !expectedManifest)) {
  throw new Error("Usage: repo <stage-pages.ts> <release folder> <Pages checkout or --verify> [--manifest-sha256=<digest>]");
}
const source = await realpath(resolve(input!));
const verifyOnly = destination === "--verify";
const target = verifyOnly ? source : await realpath(resolve(destination!));
const file = join(source, manifestName);
if (!(await facts(file))?.isFile()) throw new Error("The release receipt must be a regular file");
const bytes = await readFile(file);
if (expectedManifest && digest(bytes) !== expectedManifest) throw new Error("The candidate manifest differs from the accepted release");
const manifest = inventory(bytes, target);
const rows = manifest.files;
await prove(source, rows);
if (verifyOnly) {
  console.log(`Proved site ${manifest.site}: ${rows.length} files, ${manifest.bytes} bytes.`);
  process.exit(0);
}
if (source === target) throw new Error("The release and Pages checkout must be distinct");

async function proveCheckout(checkout: string) {
  const cname = join(checkout, "CNAME");
  if (!(await facts(cname))?.isFile() || (await readFile(cname, "utf8")).trim() !== "jack.semio-tech.com") {
    throw new Error("The target is not the Jack Pages checkout");
  }
}
await proveCheckout(target);
const generated = await realpath(join(import.meta.dir, "🗑️generated"));
const workspace = join(generated, "p" + digest(target).slice(0, 6));
await withStaticSitePublicationLockV1(target, async checkout => {
  await proveCheckout(checkout);
  const installation = { checkout, workspace };
  const oldFile = join(checkout, manifestName);
  const old = await facts(oldFile);
  if (old && !old.isFile()) throw new Error("The previous publication receipt must be a regular file");
  const oldBytes = old ? await readFile(oldFile) : undefined;
  const previous = oldBytes ? inventory(oldBytes, checkout).files : [];
  await prove(checkout, previous);

  const oldRows = new Map(previous.map(row => [row.path, row]));
  const nextNames = new Set(rows.map(row => row.path));
  const updates = rows.filter(row => oldRows.get(row.path)?.sha256 !== row.sha256)
    .sort((a, b) => Number(documents.has(a.path)) - Number(documents.has(b.path)));
  const remove = previous.filter(row => !nextNames.has(row.path)).map(row => row.path);
  for (const row of updates) if (oldRows.has(row.path)) remove.push(row.path);
  if (!updates.length && !remove.length && oldBytes?.equals(bytes)) return;
  if (old) remove.push(manifestName);
  const add = [...updates.map(row => row.path), manifestName];
  assertStaticSiteInstallationPathsV1(installation, [...add, ...remove]);
  const { staged } = await prepareStaticSiteInstallationV1(installation);
  try {
    for (const row of updates) {
      const file = join(staged, row.path);
      await mkdir(dirname(file), { recursive: true });
      await copyFile(join(source, row.path), file);
      await proveFile(staged, row);
    }
    await writeFile(join(staged, manifestName), bytes, { flag: "wx" });
    await installPreparedStaticSiteV1(installation, { add, remove });
  } catch (error) {
    await recoverStaticSite(installation);
    throw error;
  }
  await prove(checkout, rows);
  if (!(await readFile(oldFile)).equals(bytes)) throw new Error("Installed release receipt differs");
}, { workspace });
console.log(`Proved and staged site ${manifest.site}: ${rows.length} files, ${manifest.bytes} bytes.`);
