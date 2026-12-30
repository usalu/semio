import { copyFile, lstat, mkdir, open, readdir, readFile, realpath, rename, rm, rmdir, writeFile } from "node:fs/promises";
import { basename, dirname, join, resolve, sep } from "node:path";
import rules from "../📏️rules/🔣️.json" with { type: "json" };
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

type InstallationPlan = Readonly<{ remove: readonly string[]; add: readonly string[] }>;

const pathFacts = (path: string) => lstat(path).catch((error: NodeJS.ErrnoException) => {
  if (error.code === "ENOENT") return undefined;
  throw error;
});
const exists = async (path: string): Promise<boolean> => (await pathFacts(path)) !== undefined;

/** 📏️ Admits paths against the shared cross-platform maximum. */
export function assertStaticSitePathsV1(root: string, paths: readonly string[], maximumPathUnits = rules.maximumPathUnits): void {
  const limit = Math.min(maximumPathUnits, rules.maximumPathUnits);
  for (const path of paths) if (join(root, path).length > limit) throw new Error(`Path exceeds ${limit} characters: ${path}`);
}

/** 📏️ Admits every final and journal path before writing staged or backup files. */
export function assertStaticSiteInstallationPathsV1(target: string, paths: readonly string[], maximumPathUnits = rules.maximumPathUnits): void {
  const root = resolve(target), work = root + ".publishing";
  assertStaticSitePathsV1(root, paths, maximumPathUnits);
  assertStaticSitePathsV1(work, ["journal.json.pending", ".semio-installation", ...paths.flatMap(path => [`new/${path}`, `old/${path}`])], maximumPathUnits);
}

/** 🧭️ Resolves aliases through the nearest existing parent, including new publication folders. */
export async function canonicalStaticSiteTargetV1(target: string): Promise<string> {
  const absolute = resolve(target);
  try { return await realpath(absolute); }
  catch (error) {
    const parent = dirname(absolute);
    if ((error as NodeJS.ErrnoException).code !== "ENOENT" || parent === absolute) throw error;
    return join(await canonicalStaticSiteTargetV1(parent), basename(absolute));
  }
}

/** 🔒️ Serializes checkout recovery and publication across processes and releases the lock on exit. */
export async function withStaticSitePublicationLockV1<T>(target: string, publish: (canonicalTarget: string) => Promise<T>): Promise<T> {
  const canonicalTarget = await canonicalStaticSiteTargetV1(target);
  const lock = preparePersistentPhysicalLockV1(canonicalTarget + ".publishing.lock");
  try {
    if (!lock.tryLock("exclusive")) throw new Error("Publication already running for this checkout / Für diesen Checkout läuft bereits eine Veröffentlichung");
    lock.verify();
    return await publish(canonicalTarget);
  } finally { lock.close(); }
}

function installPaths(target: string, value: InstallationPlan) {
  const root = resolve(target);
  const work = root + ".publishing";
  const protectedNames = new Set([".git", "CNAME", "README.md"]);
  for (const list of [value.remove, value.add]) {
    if (!Array.isArray(list)) throw new Error("Invalid static site installation plan");
    for (const path of list) {
      if (typeof path !== "string" || path.includes("\\") || path.includes(":") || path.split("/").some(part => !part || part === "." || part === "..") || protectedNames.has(path.split("/")[0]!)) {
        throw new Error("Invalid static site installation path");
      }
    }
    if (new Set(list).size !== list.length) throw new Error("Duplicate static site installation path");
  }
  return { root, work, journal: join(work, "journal.json"), staged: join(work, "new"), saved: join(work, "old") };
}

async function admitDirectory(path: string): Promise<boolean> {
  const facts = await pathFacts(path);
  if (!facts) return false;
  if (!facts.isDirectory()) throw new Error(`Static site installation ancestor is not a plain directory: ${path}`);
  return true;
}

async function verifyPathAncestors(root: string, paths: readonly string[], signal?: AbortSignal): Promise<void> {
  if (!await admitDirectory(root)) return;
  const checked = new Map<string, boolean>();
  for (const path of paths) {
    signal?.throwIfAborted();
    let ancestor = root;
    for (const part of path.split("/").slice(0, -1)) {
      ancestor = join(ancestor, part);
      let directory = checked.get(ancestor);
      if (directory === undefined) {
        directory = await admitDirectory(ancestor);
        checked.set(ancestor, directory);
      }
      if (!directory) break;
    }
  }
}

async function verifyInstallationAncestors(paths: ReturnType<typeof installPaths>, plan: InstallationPlan, signal?: AbortSignal): Promise<void> {
  await verifyPathAncestors(paths.root, [...plan.remove, ...plan.add], signal);
  await verifyPathAncestors(paths.work, [...plan.add.map(path => `new/${path}`), ...plan.remove.map(path => `old/${path}`)], signal);
}

async function pruneEmpty(root: string, path: string): Promise<void> {
  for (let parent = dirname(join(root, path)); parent.startsWith(root + sep); parent = dirname(parent)) {
    try { await rmdir(parent); } catch { return; }
  }
}

const installationMarker = ".semio-installation";
const installationMarkerContents = "semio-static-site-installation-v1\n";

async function ownedInstallationV1(work: string): Promise<boolean> {
  if (!await admitDirectory(work)) return false;
  const marker = join(work, installationMarker);
  const facts = await pathFacts(marker);
  if (!facts && !(await readdir(work)).length) {
    await rmdir(work);
    return false;
  }
  if (!facts?.isFile() || await readFile(marker, "utf8") !== installationMarkerContents) {
    throw new Error(`Static site installation directory is not owned by the publisher: ${work}`);
  }
  return true;
}

/** 🏗️ Creates the checkout's owned staging directory while the publication lock is held. */
export async function prepareStaticSiteInstallationV1(target: string): Promise<Readonly<{ work: string; staged: string }>> {
  const { work, staged } = installPaths(target, { remove: [], add: [] });
  await mkdir(work);
  try {
    await writeFile(join(work, installationMarker), installationMarkerContents, { flag: "wx" });
    await mkdir(staged);
  } catch (error) {
    await rm(work, { recursive: true, force: true });
    throw error;
  }
  return { work, staged };
}

/** ⏪️ Restores backed-up entries and clears an interrupted installation. */
export async function recoverStaticSite(target: string): Promise<boolean> {
  const work = resolve(target) + ".publishing";
  if (!await ownedInstallationV1(work)) return false;
  const record = join(work, "journal.json");
  const facts = await pathFacts(record);
  if (!facts) { await rm(work, { recursive: true, force: true }); return false; }
  if (!facts.isFile()) throw new Error(`Static site installation journal is not a plain file: ${record}`);
  const plan: InstallationPlan = JSON.parse(await readFile(record, "utf8"));
  const paths = installPaths(target, plan);
  await verifyInstallationAncestors(paths, plan);
  const { root, staged, saved } = paths;
  for (const path of plan.add) {
    const incoming = join(staged, path), installed = join(root, path);
    if (await exists(incoming) || !await exists(installed)) continue;
    await mkdir(dirname(incoming), { recursive: true });
    await rename(installed, incoming);
    await pruneEmpty(root, path);
  }
  for (const path of plan.remove) {
    const backup = join(saved, path);
    if (!await exists(backup)) continue;
    await mkdir(dirname(join(root, path)), { recursive: true });
    await rename(backup, join(root, path));
  }
  await rm(work, { recursive: true, force: true });
  return true;
}

/** 📤️ Exchanges staged release entries and retains the previous release until optional verification succeeds. */
export async function installPreparedStaticSiteV1(
  target: string,
  plan: InstallationPlan,
  options: Readonly<{
    signal?: AbortSignal;
    progress?: (done: number, total: number, path: string) => void;
    verify?: () => Promise<void>;
  }> = {},
): Promise<void> {
  const paths = installPaths(target, plan);
  assertStaticSiteInstallationPathsV1(target, [...plan.remove, ...plan.add]);
  if (!await ownedInstallationV1(paths.work)) throw new Error("Missing static site installation directory");
  await verifyInstallationAncestors(paths, plan, options.signal);
  const { root, work, journal, staged, saved } = paths;
  const replaced = new Set(plan.remove);
  for (const path of plan.add) {
    options.signal?.throwIfAborted();
    if (!await exists(join(staged, path))) throw new Error("Missing staged site entry " + path);
    if (!replaced.has(path) && await exists(join(root, path))) throw new Error("Site entry exists outside the installation plan " + path);
  }
  const pending = journal + ".pending";
  const record = await open(pending, "wx");
  try {
    await record.writeFile(JSON.stringify(plan));
    await record.sync();
  } catch (error) {
    await record.close();
    await rm(pending);
    throw error;
  }
  await record.close();
  await rename(pending, journal);
  try {
    const replaceEntry = plan.add.includes("index.html");
    for (const path of plan.remove) {
      options.signal?.throwIfAborted();
      const current = join(root, path), backup = join(saved, path);
      if (!await exists(current)) continue;
      await mkdir(dirname(backup), { recursive: true });
      if (path === "index.html" && replaceEntry && (await lstat(current)).isFile() && (await lstat(join(staged, path))).isFile()) {
        const draft = join(work, "entry.pending");
        await copyFile(current, draft);
        const file = await open(draft, "r+");
        try { await file.sync(); } finally { await file.close(); }
        await rename(draft, backup);
        continue;
      }
      await rename(current, backup);
      await pruneEmpty(root, path);
    }
    for (const [index, path] of plan.add.entries()) {
      options.signal?.throwIfAborted();
      await mkdir(dirname(join(root, path)), { recursive: true });
      await rename(join(staged, path), join(root, path));
      options.progress?.(index + 1, plan.add.length, path);
    }
    options.signal?.throwIfAborted();
    await options.verify?.();
    options.signal?.throwIfAborted();
  } catch (error) {
    await recoverStaticSite(root);
    throw error;
  }
  await rm(journal);
  await rm(work, { recursive: true, force: true });
}
