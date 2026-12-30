import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { link, lstat, mkdtemp, open, readdir, rm, writeFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";

const schema = "semio.pdf.pages-static-site/v1";
const sha = value => typeof value === "string" && /^[0-9a-f]{64}$/u.test(value);

/** 🧾️ Publishes a complete release receipt and only permits identical retry content. */
export async function publishVerifiedReceipt(output, receipt) {
  const content = JSON.stringify(receipt, null, 2) + "\n";
  const temporary = await mkdtemp(join(dirname(output), ".seal-"));
  try {
    const pending = join(temporary, "receipt");
    await writeFile(pending, content, { flag: "wx" });
    try { await link(pending, output); }
    catch (error) {
      if (error.code !== "EEXIST") throw error;
      const unstable = () => new Error("Expected an existing stable regular file: " + output);
      for (let attempt = 0; attempt < 2; attempt++) {
        const before = await lstat(output, { bigint: true });
        if (!before.isFile()) throw unstable();
        const prior = await open(output, "r");
        try {
          if (!sameFileState(before, await prior.stat({ bigint: true }))) continue;
          const existing = await prior.readFile("utf8");
          if (!sameFileState(before, await lstat(output, { bigint: true }))) continue;
          if (existing !== content) throw new Error("Existing release receipt is different: " + output);
          return;
        } finally { await prior.close(); }
      }
      throw unstable();
    }
  } finally { await rm(temporary, { recursive: true, force: true }); }
}

function sameFileState(first, last) {
  return first.ino === last.ino && first.dev === last.dev && first.mode === last.mode &&
    first.mtimeNs === last.mtimeNs && first.ctimeNs === last.ctimeNs && first.size === last.size;
}

async function verifyCustody(custody, phase) {
  for (const [file, initial] of custody) {
    const current = await lstat(file, { bigint: true }).catch(error => {
      if (error.code === "ENOENT") return undefined;
      throw error;
    });
    if (!current || !sameFileState(initial, current)) {
      throw new Error("Site " + (initial.isDirectory() ? "directory" : "asset") + " changed " + phase + ": " + file);
    }
  }
}

/** 🧬️ Hashes every regular staged asset in a stable, portable path order. */
async function collectSite(site, captureSha256) {
  if (!sha(captureSha256)) throw new Error("Missing static release capture identity");
  const rows = new Map(), custody = new Map();
  let bytes = 0;
  async function visit(directory, prefix = "") {
    const directoryState = await lstat(directory, { bigint:true });
    if (!directoryState.isDirectory()) throw new Error("The release site is not a physical directory: " + prefix);
    custody.set(directory, directoryState);
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const file = join(directory, entry.name);
      const key = prefix + entry.name.normalize("NFC");
      if (entry.isDirectory()) { await visit(file, key + "/"); continue; }
      if (!entry.isFile() || rows.has(key)) throw new Error("Expected distinct regular site assets at " + key);
      const first = await lstat(file, { bigint: true });
      if (!first.isFile()) throw new Error("Expected a regular asset at " + key);
      const hash = createHash("sha256");
      let size = 0;
      for await (const chunk of createReadStream(file)) { hash.update(chunk); size += chunk.length; }
      const last = await lstat(file, { bigint: true });
      if (!sameFileState(first, last) || BigInt(size) !== last.size) {
        throw new Error("Site asset changed while sealing: " + key);
      }
      custody.set(file, last);
      bytes += size;
      rows.set(key, [key, size, hash.digest("hex")]);
    }
  }
  await visit(site);
  await verifyCustody(custody, "while sealing");
  if (!rows.has("index.html")) throw new Error("The release site has no index");
  const inventory = [...rows.values()].sort((first, second) => Buffer.compare(Buffer.from(first[0]), Buffer.from(second[0])));
  const identity = { schema, captureSha256, sha256: createHash("sha256").update(JSON.stringify(inventory)).digest("hex"), files: rows.size, bytes };
  return { identity, rows, custody };
}

/** 📦️ Measures an exact static distribution without exposing its individual asset rows. */
export async function snapshotSite(site, captureSha256) {
  return (await collectSite(site, captureSha256)).identity;
}

async function requireSiteSeal(site, captureSha256, seal, requiredAssets = new Map()) {
  if (seal?.schema !== schema || seal.captureSha256 !== captureSha256 || !sha(seal.sha256)) {
    throw new Error("Static site seal does not match the capture");
  }
  const { identity, rows, custody } = await collectSite(site, captureSha256);
  if (identity.sha256 !== seal.sha256 || identity.files !== seal.files || identity.bytes !== seal.bytes) {
    throw new Error("Static asset inventory changed after sealing");
  }
  for (const [name, asset] of requiredAssets) {
    const row = rows.get(name);
    if (!row || row[1] !== asset.bytes || row[2] !== asset.sha256) {
      throw new Error("The release asset differs from the compiler proof: " + name);
    }
  }
  return { identity, custody };
}

/** 🛡️ Requires the staged inventory to match the site served during acceptance. */
export async function verifySiteSeal(site, captureSha256, seal, requiredAssets) {
  return (await requireSiteSeal(site, captureSha256, seal, requiredAssets)).identity;
}

/** 🎟️ Keeps the verified physical stage bound to a browser run. */
export async function admitAcceptanceSite(site, seal) {
  if (seal?.site !== basename(site)) throw new Error("The browser run seal belongs to a different static site");
  const { identity: { sha256, captureSha256 }, custody } = await requireSiteSeal(site, seal.captureSha256, seal);
  return {
    identity: { sha256, captureSha256 },
    assertUnchanged: () => verifyCustody(custody, "during browser acceptance"),
  };
}

/** 📍 Returns the sealed identities a browser report must bind. */
export async function verifyAcceptanceSite(site, seal) {
  return (await admitAcceptanceSite(site, seal)).identity;
}
