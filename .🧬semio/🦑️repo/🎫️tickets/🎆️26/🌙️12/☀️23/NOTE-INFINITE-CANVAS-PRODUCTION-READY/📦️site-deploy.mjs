import { createHash } from "node:crypto";
/** 📦️ Stages a verified site in a Pages checkout with rollback and an exact managed inventory. */
import { cpSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { evidenceFile, siteFingerprint } from "./📦️site-evidence.mjs";

const entryExists = path => lstatSync(path, { throwIfNoEntry: false }) !== undefined;
const siteEntries = root => readdirSync(root).filter(name => name !== evidenceFile).sort();
const copyEntry = (source, target) => cpSync(source, target, { recursive: true, errorOnExist: true, force: false });
const readJson = path => JSON.parse(readFileSync(path, "utf8"));

function validEntries(entries) {
  return Array.isArray(entries) && entries.length > 0 && new Set(entries).size === entries.length &&
    entries.every(name => typeof name === "string" && name.length > 0 && !/[\\/]/u.test(name) &&
      name !== evidenceFile && (!name.startsWith(".") || name === ".nojekyll"));
}

function* inventory(root, entries, prefix = "") {
  for (const name of entries) {
    const path = join(root, name);
    const stat = lstatSync(path);
    const relative = prefix + name;
    if (stat.isDirectory()) yield* inventory(path, readdirSync(path), relative + "/");
    else if (stat.isFile()) yield [relative, readFileSync(path)];
    else throw new Error("expected a regular site file at " + path);
  }
}

/** 🌐️ Lists the URL and bytes of each runtime asset to stage for offline use. */
export function pagesOfflineAssets(root) {
  const runtime = siteEntries(root).filter(name => name !== "CNAME" && name !== ".nojekyll");
  return Array.from(inventory(root, runtime), ([name, bytes]) => {
    const result = { path: "/" + name.split("/").map(encodeURIComponent).join("/"), bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
    const core = /^(.*)\/([^/]+)\.core[0-9]*\.wasm(?:\.gz\.bin)?$/u.exec(name);
    if (!core) return result;
    const directory = join(root, ...core[1].split("/"));
    const bridgePath = join(directory, "🌉️bridge.js");
    if (!entryExists(bridgePath)) return result;
    if (!lstatSync(bridgePath).isFile()) throw new Error("invalid offline component bridge: " + name);
    const declared = /const COMPONENT_RECEIPTS = new Map\((\[[^\n]*\])\);/u.exec(readFileSync(bridgePath, "utf8"));
    if (!declared) throw new Error("offline component receipt mapping is missing: " + name);
    const mappings = JSON.parse(declared[1]);
    if (!Array.isArray(mappings) || mappings.some(row => !Array.isArray(row) || row.length !== 2 || row.some(value => typeof value !== "string")) || new Set(mappings.map(row => row[0])).size !== mappings.length) throw new Error("invalid offline component receipt mapping: " + name);
    const receiptName = mappings.find(row => row[0] === core[2])?.[1] ?? "🧾️receipt.json";
    if (basename(receiptName) !== receiptName || receiptName === "." || receiptName === ".." || receiptName.includes("\\")) throw new Error("invalid offline receipt name: " + name);
    const receiptPath = join(directory, receiptName);
    if (!entryExists(receiptPath) || !lstatSync(receiptPath).isFile()) throw new Error("offline component receipt is missing: " + name);
    const digest = JSON.parse(readFileSync(receiptPath, "utf8")).wasmSha256;
    if (typeof digest !== "string" || !/^[a-f0-9]{64}$/u.test(digest)) throw new Error("invalid offline component digest: " + name);
    return { ...result, revision: digest.slice(0, 32) };
  });
}

/** 🪪️ Seals the build inventory used to verify copies and retire prior release files. */
export function sealSiteInventory(root, profile) {
  const entries = siteEntries(root);
  if (!validEntries(entries)) throw new Error("invalid site inventory");
  const release = { profile, artifact: siteFingerprint(inventory(root, entries)), entries };
  writeFileSync(join(root, evidenceFile), JSON.stringify(release) + "\n", { flag: "wx" });
  return release;
}

function readSite(root, expected, exact, profiles) {
  const identity = join(root, evidenceFile);
  if (!lstatSync(identity).isFile()) throw new Error("expected a regular release manifest at " + identity);
  const release = readJson(identity);
  if (!profiles.includes(release.profile) || !validEntries(release.entries) || typeof release.artifact !== "string" ||
      !/^[a-f0-9]{64}$/u.test(release.artifact) || (expected !== undefined && release.artifact !== expected) ||
      (exact && JSON.stringify(release.entries) !== JSON.stringify(siteEntries(root))) ||
      siteFingerprint(inventory(root, release.entries)) !== release.artifact) {
    throw new Error("site must match the release artifact at " + root);
  }
  return release;
}

/** 🔍️ Checks the sealed profile, complete inventory and bytes of an unpublished site. */
export function verifySiteInventory(root, profile, artifact) {
  return readSite(root, artifact, true, [profile]);
}

function saveJson(path, data) {
  const pending = path + ".tmp";
  writeFileSync(pending, JSON.stringify(data) + "\n");
  renameSync(pending, path);
}

function restoreCheckout(work, checkout) {
  const planPath = join(work, "recovery.json");
  const progressPath = join(work, "progress.json");
  if (entryExists(join(work, "committed")) || !entryExists(progressPath)) return;
  const { checkout: owner, entries, saved, backupArtifact } = readJson(planPath);
  const changed = readJson(progressPath);
  const restored = names => Array.isArray(names) && new Set(names).size === names.length &&
    names.every(name => name === evidenceFile || validEntries([name]));
  if (owner !== checkout || !restored(entries) || !restored(saved) || !restored(changed) ||
      ![...saved, ...changed].every(name => entries.includes(name))) {
    throw new Error("invalid Pages recovery journal at " + work);
  }
  const backup = join(work, "backup");
  if (siteFingerprint(inventory(backup, saved)) !== backupArtifact) {
    throw new Error("the Pages recovery backup no longer matches its journal");
  }
  for (const name of [...changed].reverse()) {
    const destination = join(checkout, name);
    rmSync(destination, { recursive: true, force: true });
    if (saved.includes(name)) copyEntry(join(backup, name), destination);
  }
}

function inactive(owner) {
  if (!Number.isSafeInteger(owner.pid) || owner.pid <= 0 ||
      typeof owner.token !== "string" || !/^deploy-claim-[a-zA-Z0-9]+$/u.test(owner.token)) {
    throw new Error("invalid Pages deployment owner");
  }
  if (owner.state === "recoverable") return true;
  if (owner.state !== undefined) throw new Error("invalid Pages deployment owner state");
  try {
    process.kill(owner.pid, 0);
    return false;
  } catch (error) {
    if (error.code === "ESRCH") return true;
    if (error.code === "EPERM") return false;
    throw error;
  }
}

function claimRecovery(lock, claim, owner) {
  const seen = new Set();
  while (inactive(owner)) {
    if (seen.has(owner.token)) throw new Error("cyclic Pages recovery journal");
    seen.add(owner.token);
    const marker = join(lock, "recovery-" + owner.token);
    try {
      linkSync(claim, marker);
      return marker;
    } catch (error) {
      if (error.code !== "EEXIST") throw error;
      owner = readJson(marker);
    }
  }
  throw new Error("a Pages deployment is already running");
}

function lockCheckout(generated, checkout, remove) {
  const claim = mkdtempSync(join(generated, "deploy-claim-"));
  const lock = join(generated, "deploy");
  const ownerFile = join(lock, "owner.json");
  const claimFile = join(claim, "owner.json");
  const owner = { pid: process.pid, token: basename(claim) };
  writeFileSync(claimFile, JSON.stringify(owner));
  try {
    try {
      renameSync(claim, lock);
    } catch (error) {
      if (!entryExists(ownerFile)) throw error;
      const previousOwner = readJson(ownerFile);
      const marker = claimRecovery(lock, claimFile, previousOwner);
      let ownerPublished = false;
      try {
        saveJson(ownerFile, owner);
        ownerPublished = true;
        restoreCheckout(lock, checkout);
      } catch (recovery) {
        try {
          if (ownerPublished) saveJson(ownerFile, previousOwner);
          rmSync(marker);
        } catch (release) {
          throw new AggregateError([recovery, release], "Pages recovery claim release failed; backup retained");
        }
        throw recovery;
      }
      try {
        writeFileSync(join(lock, "committed"), "");
        for (const entry of ["next", "backup", "recovery.json", "recovery.json.tmp", "progress.json", "progress.json.tmp", "committed"]) {
          remove(join(lock, entry), { recursive: true, force: true });
        }
      } catch (cleanup) {
        try { saveJson(ownerFile, { ...owner, state: "recoverable" }); }
        catch (release) { throw new AggregateError([cleanup, release], "Pages recovery cleanup failed; ownership retained"); }
        throw cleanup;
      }
    }
    return lock;
  } finally {
    rmSync(claim, { recursive: true, force: true });
  }
}

/** 🚚️ Installs the verified build and restores the previous inventory if a file copy fails. */
export function deployVerifiedSite(source, checkout, generated, artifact, copy = copyEntry, remove = rmSync) {
  deploySite(source, checkout, generated, artifact, "release", copy, remove);
}

/** 🧪️ Installs the browser-verified prototype while preserving any qualified release already present. */
export function deployProofOfConceptSite(source, checkout, generated, artifact) {
  deploySite(source, checkout, generated, artifact, "prototype", copyEntry, rmSync);
}

function deploySite(source, checkout, generated, artifact, profile, copy, remove) {
  const lock = lockCheckout(generated, checkout, remove);
  const work = lock;
  let preserveBackup = false;
  try {
    const release = readSite(source, artifact, true, [profile]);
    const identity = join(checkout, evidenceFile);
    const previous = entryExists(identity) ? readSite(checkout, undefined, false, ["release", "prototype"]) : undefined;
    if (profile === "prototype" && previous?.profile === "release") {
      throw new Error("a proof of concept cannot replace a qualified release");
    }
    const owned = new Set(previous ? [...previous.entries, evidenceFile] : []);
    const entries = [...new Set([...(previous?.entries ?? []), ...release.entries, evidenceFile])].filter(name => {
      const current = join(checkout, name);
      if (!entryExists(current) || owned.has(name)) return true;
      if (name === "CNAME" && lstatSync(current).isFile()) {
        const existing = readFileSync(current, "utf8");
        const desired = readFileSync(join(source, name), "utf8");
        if (existing.trim() === desired.trim()) return existing !== desired;
      }
      throw new Error("release would overwrite an existing checkout entry: " + name);
    });
    const next = join(work, "next");
    const backup = join(work, "backup");
    mkdirSync(backup, { recursive: true });
    copyEntry(source, next);
    readSite(next, artifact, true, [profile]);

    const saved = entries.filter(name => entryExists(join(checkout, name)));
    for (const name of saved) copyEntry(join(checkout, name), join(backup, name));
    const backupArtifact = siteFingerprint(inventory(backup, saved));
    if (backupArtifact !== siteFingerprint(inventory(checkout, saved))) {
      throw new Error("the release backup differs from the checkout");
    }
    saveJson(join(work, "recovery.json"), { checkout, entries, saved, backupArtifact });

    const changed = [];
    try {
      for (const name of entries) {
        const destination = join(checkout, name);
        changed.push(name);
        saveJson(join(work, "progress.json"), changed);
        rmSync(destination, { recursive: true, force: true });
        const staged = join(next, name);
        if (entryExists(staged)) copy(staged, destination);
      }
      readSite(checkout, artifact, false, [profile]);
      writeFileSync(join(work, "committed"), "");
    } catch (error) {
      try {
        restoreCheckout(work, checkout);
      } catch (rollback) {
        preserveBackup = true;
        try { const ownerFile = join(lock, "owner.json"); saveJson(ownerFile, { ...readJson(ownerFile), state: "recoverable" }); }
        catch (release) { throw new AggregateError([error, rollback, release], "release rollback failed; ownership and backup retained at " + backup); }
        throw new AggregateError([error, rollback], "release rollback failed, backup kept at " + backup);
      }
      throw error;
    }
  } finally {
    if (!preserveBackup) rmSync(lock, { recursive: true, force: true });
  }
}
