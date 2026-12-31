import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, mkdir, open, readdir, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { BUNDLES, LARGE, TREES } from "./site/release.mjs";
import { openCandidate } from "./site/compact-candidate.mjs";
import { siteModuleRouteV1 } from "./bim-site-route.mjs";
import { verifyPagesBrowserProofV1 } from "./bim-acceptance-runner.mjs";
import { assertGuardedBimComponentReceiptV1, readGuardedBimBuildV1 } from "./bim-compiled-component.ts";
import { readPagesAcceptanceBundleV1 } from "./bim-pages-acceptance-bundle.mjs";
import { verifyPagesVisualVerdictV1 } from "./bim-pages-visual-verdict.mjs";
import { verifyBimSpeedProofV1 } from "./bim-speed-proof.ts";
import { verifyUpgradeProofV1 } from "./site/upgrade-proof.mjs";

const os = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
export const BIM_PAGES_BUDGET_PATHS_V1 = [
  os + "/🌐️site/🧬️schema/🔣️.json",
  "✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🌐️site/🔣️.json",
] as const;
const moduleUrl = (path: string) => new URL("../../../../../../../" + os + "/" + path, import.meta.url).href;
const { SITE_MANIFEST, readSitePromotionCandidateV1, sitePromotionReceiptTextV1 } = await import(moduleUrl("🌐️site/📤️publication/🟦️.ts"));
const { parseComponentReceiptV1, SHIPPED_COMPONENT_PROFILE, COMPONENT_TARGET } = await import(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts", import.meta.url).href);
const {
  assertStaticSiteInstallationPathsV1,
  installPreparedStaticSiteV1,
  prepareStaticSiteInstallationV1,
  recoverStaticSite,
  withStaticSitePublicationLockV1,
} = await import(moduleUrl("🚚️distribution/🌐️static-site/📤️installation/🟦️.ts"));

type Entry = Readonly<{ path: string; bytes: number; sha256: string; executable?: boolean }>;
type Baseline = Readonly<{ schema: string; root: string; head: string; committedHead?: string; indexSha256: string; currentTrees: string[]; committedTrees: string[]; files: Entry[] }>;
type PinnedReceipt = Readonly<{ path: string; sha256: string }>;
type Acceptance = PinnedReceipt & Readonly<{ build: PinnedReceipt }>;
const preserved = new Set([".git", "CNAME", "README.md", ".nojekyll"]);
const sha256Pattern = /^[a-f0-9]{64}$/u;
const exec = promisify(execFile);

/** 📋️ Validates inventory rows before using them to read or replace files. */
function inventory(entries: readonly Entry[]): Map<string, Entry> {
  const result = new Map<string, Entry>(), canonical = new Set<string>();
  for (const entry of entries) {
    const { path, bytes, sha256 } = entry;
    if (typeof path !== "string" || /[\\:\u0000-\u001f]/u.test(path)
      || path.split("/").some(part => !part || part === "." || part === "..")
      || !Number.isSafeInteger(bytes) || bytes < 0 || !sha256Pattern.test(sha256) || (entry.executable !== undefined && typeof entry.executable !== "boolean")) {
      throw new Error("Invalid inventory row");
    }
    const key = path.normalize("NFC").toLowerCase();
    if (canonical.has(key)) throw new Error("Duplicate or aliased inventory path " + path);
    canonical.add(key);
    result.set(path, entry);
  }
  return result;
}

/** 🌳️ Enumerates plain files and refuses symbolic links and special files. */
async function listFiles(root: string, ignoreGit = false, prefix = ""): Promise<string[]> {
  const files: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    if (ignoreGit && prefix === "" && entry.name === ".git") continue;
    const path = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isDirectory()) files.push(...await listFiles(root, false, path));
    else if (entry.isFile()) files.push(path);
    else throw new Error("Unexpected filesystem entry " + path);
  }
  return files;
}

/** 📏️ Reads the contents without buffering large WASM or asset files. */
async function fingerprint(path: string, signal?: AbortSignal, maximumBytes = Infinity): Promise<{ bytes: number; sha256: string }> {
  if (!(await lstat(path)).isFile()) throw new Error("Expected a plain file " + path);
  const handle = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    const before = await handle.stat();
    if (!before.isFile() || before.size > maximumBytes) throw new Error("File size exceeds the expected bound " + path);
    const hash = createHash("sha256");
    let bytes = 0;
    for await (const chunk of handle.createReadStream({ signal, autoClose: false })) {
      bytes += chunk.length;
      if (bytes > maximumBytes) throw new Error("File size exceeds the expected bound " + path);
      hash.update(chunk);
    }
    const after = await handle.stat();
    if (after.size !== bytes || before.size !== after.size || before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs) throw new Error("File changed while verifying " + path);
    return { bytes, sha256: hash.digest("hex") };
  } finally { await handle.close(); }
}

/** 🧾️ Requires all and only the known inventory files. */
function checkPaths(paths: readonly string[], expected: ReadonlySet<string>): void {
  for (const path of paths) if (!expected.has(path)) throw new Error("Unexpected inventory file " + path);
  if (paths.length !== expected.size) throw new Error("Inventory is missing expected files");
}

/** 🧬️ Verifies the pinned Git identity without changing repository state. */
async function checkGit(root: string, baseline: Baseline, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const stdout = await exec("repo", ["tools", "exec", "--light", "git", "--", "--no-optional-locks", "-C", root, "rev-parse", "--verify", "HEAD"], {
    encoding: "utf8", maxBuffer: 65536, signal,
  }).then(result => result.stdout, error => {
    signal?.throwIfAborted();
    throw new Error("Pages HEAD could not be verified", { cause: error });
  });
  signal?.throwIfAborted();
  if (stdout.trim() !== baseline.head) throw new Error("Pages HEAD changed");
  if (!(await lstat(join(root, ".git"))).isDirectory()) throw new Error("Expected the physical Pages Git directory");
  if ((await fingerprint(join(root, ".git", "index"), signal)).sha256 !== baseline.indexSha256) throw new Error("Pages index changed");
}

/** 🧾️ Compares every expected file, including its executable bit when recorded. */
async function checkInventory(root: string, expected: ReadonlyMap<string, Entry>, signal?: AbortSignal, ignoreGit = true): Promise<void> {
  checkPaths(await listFiles(root, ignoreGit), new Set(expected.keys()));
  for (const entry of expected.values()) {
    signal?.throwIfAborted();
    const path = join(root, entry.path), actual = await fingerprint(path, signal, entry.bytes);
    if (actual.bytes !== entry.bytes || actual.sha256 !== entry.sha256 || entry.executable !== undefined && Boolean((await lstat(path)).mode & 0o111) !== entry.executable) throw new Error("Pages file changed at " + entry.path);
  }
}

/** 🧰️ Checks the complete physical export against the issued file inventory before packaging. */
export async function verifyBimFileInventoryV1(root: string, entries: readonly Entry[], signal?: AbortSignal): Promise<void> {
  const directory = resolve(root);
  signal?.throwIfAborted();
  if (!(await lstat(directory)).isDirectory() || await realpath(directory) !== directory) throw new Error("Expected the physical BIM export directory");
  await checkInventory(directory, inventory(entries), signal, false);
}

/** 📚️ Checks the complete reviewed dirty checkout before installation. */
async function checkCheckout(root: string, baseline: Baseline, known: ReadonlyMap<string, Entry>, signal?: AbortSignal): Promise<void> {
  if (root !== baseline.root) throw new Error("Pages checkout differs from reviewed root");
  await checkGit(root, baseline, signal);
  await checkInventory(root, known, signal);
}

/** 🧭 Verifies the pinned Git identity and the complete reviewed Pages worktree. */
export async function verifyBimPagesCheckoutV1(baseline: Baseline, signal?: AbortSignal): Promise<void> {
  const root = resolve(baseline.root);
  if (await realpath(root) !== root) throw new Error("Expected the physical Pages checkout");
  await requireIdleBimPagesCheckoutV1(root);
  await checkCheckout(root, baseline, inventory(baseline.files), signal);
  await checkGit(root, baseline, signal);
}

/** 🔏️ Seals the immutable Pages layout with the normal transactional publication receipt. */
export async function sealBimPagesCandidateV1(candidatePath: string, componentSha256: string, signal?: AbortSignal, compiler?: Parameters<typeof assertGuardedBimComponentReceiptV1>[1], sourceRoot = process.cwd()) {
  if (!sha256Pattern.test(componentSha256)) throw new Error("Expected the accepted component SHA-256");
  const candidate = resolve(candidatePath);
  const view = await openCandidate(candidate, { signal });
  if ((await readdir(candidate)).includes(SITE_MANIFEST)) throw new Error("Expected a fresh Pages candidate");
  const files: readonly Entry[] = view.entries;
  const found = inventory(files), paths = [...found.keys()];
  checkCandidatePathsV1(paths);
  if (!found.get("index.html")?.bytes || !found.get("storage-worker.js")?.bytes || found.get(".nojekyll")?.bytes !== 0 || !found.has("release.json")) throw new Error("Incomplete immutable Pages candidate");
  const release = JSON.parse((await view.readFile("release.json")).toString("utf8")) as { trees: string[]; large: Record<string, string> };
  const names = [...TREES, BUNDLES];
  if (!Array.isArray(release.trees) || release.trees.length !== names.length || !release.large || typeof release.large !== "object" || Array.isArray(release.large)) throw new Error("Invalid immutable Pages release");
  const treeFor = (name: string) => {
    const matches = release.trees.filter(tree => typeof tree === "string" && tree.startsWith(`/${name}.`) && /^[a-f0-9]{16}\/$/u.test(tree.slice(name.length + 2)));
    if (matches.length !== 1 || !paths.some(path => `/${path}`.startsWith(matches[0]!))) throw new Error(`Invalid Pages release tree ${name}`);
    return matches[0]!;
  };
  const trees = names.map(treeFor);
  const oldTree = paths.find(path => names.some(name => path.startsWith(name + ".")) && !trees.some(tree => `/${path}`.startsWith(tree)));
  if (oldTree) throw new Error(`Candidate includes a different release tree at ${oldTree}`);
  const large = files.filter(({ path, bytes }) => bytes >= LARGE && trees.some(tree => `/${path}`.startsWith(tree)));
  if (Object.keys(release.large).length !== large.length) throw new Error("Immutable Pages asset inventory differs");
  for (const file of large) if (release.large[`/${file.path}`] !== file.sha256) throw new Error(`Immutable Pages asset changed at ${file.path}`);
  const module = trees[0]!.slice(1) + "🏬️bim/";
  const readModule = async (name: string) => {
    const path = module + name;
    if (!found.has(path)) throw new Error(`Missing component receipt at ${path}`);
    return JSON.parse((await view.readFile(path)).toString("utf8"));
  };
  if (!found.has(module + "🧾️receipt.json")) throw new Error("Missing component receipt");
  const receiptText = new TextDecoder("utf-8", { fatal: true }).decode(await view.readFile(module + "🧾️receipt.json"));
  const receipt = compiler ? assertGuardedBimComponentReceiptV1(receiptText, compiler) : parseComponentReceiptV1(receiptText);
  const transpile = await readModule("🧾️transpile.json");
  if (receipt.pluginId !== "bim" || receipt.packageId !== "semio:bim" || receipt.profile !== SHIPPED_COMPONENT_PROFILE || receipt.target !== COMPONENT_TARGET || receipt.wasmSha256 !== componentSha256 || transpile.rawComponentSha256 !== componentSha256) throw new Error("Pages component differs from the accepted build");
  if (!isAbsolute(sourceRoot)) throw new Error("An absolute BIM Pages source root is required");
  const [schema, declaration] = await Promise.all(BIM_PAGES_BUDGET_PATHS_V1.map(async path =>
    JSON.parse(await readFile(join(sourceRoot, path), { encoding: "utf8", signal }))));
  const { maxFileBytes, maxTotalBytes } = schema?.["x-semio-host-limits"] ?? {};
  const budgetBytes = declaration?.budgetBytes;
  if (![maxFileBytes, maxTotalBytes, budgetBytes].every(value => Number.isSafeInteger(value) && value > 0)) throw new Error("Invalid BIM Pages budget policy");
  const text = sitePromotionReceiptTextV1(files);
  const bytes = files.reduce((total, file) => total + file.bytes, Buffer.byteLength(text));
  if (bytes > Math.min(budgetBytes, maxTotalBytes) || files.some(file => file.bytes > maxFileBytes)) throw new Error("The BIM Pages candidate exceeds the host budget");
  signal?.throwIfAborted();
  await writeFile(join(candidate, SITE_MANIFEST), text, { flag: "wx" });
  return { receiptSha256: createHash("sha256").update(text).digest("hex"), componentSha256, bytes, files: files.length };
}

/** 🧰️ Reserves checkout metadata for the transactional Pages publisher. */
function checkCandidatePathsV1(paths: Iterable<string>): void {
  const forbidden = new Set([".git", "cname", "readme.md", SITE_MANIFEST]);
  for (const path of paths) {
    const head = path.split("/")[0]!.toLowerCase();
    if (forbidden.has(head) || head === ".nojekyll" && path !== ".nojekyll") throw new Error("Unexpected Pages candidate path " + path);
  }
}

/** 📁️ Verifies the pinned native ownership receipt against every compact candidate object. */
export async function readSealedBimPagesCandidateV1(candidate: string, pin: string, signal?: AbortSignal) {
  if (!sha256Pattern.test(pin)) throw new Error("Expected the accepted candidate ownership receipt digest");
  const view = await openCandidate(candidate, { signal });
  checkCandidatePathsV1(view.entries.map((entry: Entry) => entry.path));
  const owned = Buffer.from(sitePromotionReceiptTextV1(view.entries));
  const sealPath = join(candidate, SITE_MANIFEST);
  const { bytes, sha256 } = await fingerprint(sealPath, signal, owned.length);
  if (bytes !== owned.length || sha256 !== pin || createHash("sha256").update(owned).digest("hex") !== pin) throw new Error("Candidate receipt digest differs from its pin");
  if (!view.entries.some((entry: Entry) => entry.path === "index.html")) throw new Error("Candidate site has no index.html");
  return { view, owned };
}


async function verifyBimPagesAcceptanceV1(view: Awaited<ReturnType<typeof openCandidate>>, candidateSha256: string, baseline: Baseline, baselineSha256: string, checkout: string, acceptance: Acceptance, signal?: AbortSignal) {
  const { records } = await readPagesAcceptanceBundleV1(acceptance.path, acceptance.sha256, signal);
  const releaseBytes = await view.readFile("release.json");
  const releaseSha256 = createHash("sha256").update(releaseBytes).digest("hex");
  const module = siteModuleRouteV1(JSON.parse(releaseBytes.toString("utf8"))).slice(1);
  const build = await readGuardedBimBuildV1(acceptance.build.path, acceptance.build.sha256, signal);
  const componentText = new TextDecoder("utf-8", { fatal: true }).decode(await view.readFile(module + "🧾️receipt.json"));
  const component = assertGuardedBimComponentReceiptV1(componentText, build.compiler);
  if (component.target !== COMPONENT_TARGET) throw new Error("Pages acceptance requires the released BIM component target");
  const browser = verifyPagesBrowserProofV1(records.browser.bytes, records.browser.sha256, {
    candidateSha256, componentSha256: component.wasmSha256, releaseSha256,
    sourceCut: build.candidateDigest, provenanceSha256: build.compiler.provenanceSha256,
  });
  signal?.throwIfAborted();
  await verifyPagesVisualVerdictV1({ evidenceDir: dirname(records.browser.path), candidateSha256, browserProofBytes: records.browser.bytes, verdictBytes: records.visual.bytes, signal });
  signal?.throwIfAborted();
  await verifyBimSpeedProofV1(records.speed.bytes, browser, dirname(records.speed.path),signal);
  signal?.throwIfAborted();
  const { expectedUpgradeCohortPinsV1 } = await import("./site/upgrade-custody.mjs");
  const cohorts = await expectedUpgradeCohortPinsV1(baseline, checkout, signal);
  verifyUpgradeProofV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(records.upgrade.bytes)), { candidateSha256, releaseSha256, baselineSha256, suiteSha256: browser.suiteSha256, cohorts });
  signal?.throwIfAborted();
}

async function requireIdleBimPagesCheckoutV1(root: string) {
  const pending = await lstat(root + ".publishing").catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (pending) throw new Error("An interrupted publication must be recovered with --recover before checking or installing a candidate");
}

/** ⏪️ Recovers an owned interrupted BIM Pages publication under its checkout lock. */
export async function recoverBimPagesCheckoutV1(destination: string, signal?: AbortSignal): Promise<boolean> {
  const checkout = await realpath(destination);
  return withStaticSitePublicationLockV1(checkout, async (root: string) => {
    signal?.throwIfAborted();
    const cname = join(root, "CNAME");
    if (!(await lstat(cname)).isFile() || (await readFile(cname, "utf8")).trim() !== "bim.semio-tech.com") throw new Error("Unexpected Pages metadata");
    signal?.throwIfAborted();
    return recoverStaticSite(root);
  });
}

/** 🧭️ Plans or installs a previously accepted local Pages candidate. */
export async function installBimPages(candidatePath: string, destinationPath: string, baselinePath: string, baselinePin: string, pin: string, apply: boolean, signal?: AbortSignal, acceptance?: Acceptance) {
  if (apply && !acceptance) throw new Error("Installing requires a complete Pages acceptance bundle");
  if (acceptance && !acceptance.build?.path) throw new Error("Pages acceptance requires the separately pinned guarded build receipt");
  const candidate = resolve(candidatePath), destination = await realpath(destinationPath);
  const distinct = (root: string, other: string) => { const path = relative(root, other); return path === ".." || path.startsWith(".." + sep) || isAbsolute(path); };
  if (!distinct(candidate, destination) || !distinct(destination, candidate)) throw new Error("Candidate and checkout must be disjoint");
  if (!sha256Pattern.test(pin) || !sha256Pattern.test(baselinePin)) throw new Error("Expected candidate and baseline SHA-256 pins");
  const baselineBytes = await readFile(baselinePath);
  if (createHash("sha256").update(baselineBytes).digest("hex") !== baselinePin) throw new Error("Baseline digest differs from its pin");
  const baseline: Baseline = JSON.parse(baselineBytes.toString("utf8"));
  if (baseline.schema !== "bim-pages-checkout/v1" || !/^[a-f0-9]{40}$/u.test(baseline.head) || (baseline.committedHead !== undefined && !/^[a-f0-9]{40}$/u.test(baseline.committedHead)) || !sha256Pattern.test(baseline.indexSha256) || !Array.isArray(baseline.files) || !Array.isArray(baseline.currentTrees) || !Array.isArray(baseline.committedTrees)) throw new Error("Unexpected reviewed Pages inventory");
  const known = inventory(baseline.files);
  for (const entry of known.values()) if (typeof entry.executable !== "boolean") throw new Error("Missing executable bit " + entry.path);
  if (!known.has("index.html") || !known.has("release.json") || !["CNAME", "README.md", ".nojekyll"].every(path => known.has(path)) || known.has(".git")) throw new Error("Invalid reviewed Pages inventory");
  if ((await readFile(join(destination, "CNAME"), "utf8")).trim() !== "bim.semio-tech.com" || known.get(".nojekyll")!.bytes !== 0) throw new Error("Unexpected Pages metadata");
  const cohortTrees = [baseline.currentTrees, baseline.committedTrees];
  const canonicalTree = (tree: string) => tree.normalize("NFC").toLowerCase();
  const validTree = (tree: string) => typeof tree === "string" && tree && !/[\\/:\u0000-\u001f]/u.test(tree) && tree !== "." && tree !== "..";
  if (cohortTrees.some(trees => !trees.length || !trees.every(validTree) || new Set(trees.map(canonicalTree)).size !== trees.length)) throw new Error("Invalid retained trees");
  const trees = [...new Set(cohortTrees.flat())];
  if (new Set(trees.map(canonicalTree)).size !== trees.length || trees.some(tree => ![...known.keys()].some(path => path.startsWith(tree + "/")))) throw new Error("Invalid retained trees");
  const retained = new Map([...known].filter(([path]) => preserved.has(path) || trees.some(tree => path.startsWith(tree + "/"))));
  const { view, owned } = await readSealedBimPagesCandidateV1(candidate, pin, signal);
  const incoming = inventory(view.entries);
  const retainedNames = new Set([...retained.keys()].map(path => path.normalize("NFC").toLowerCase()));
  const retainedTrees = trees.map(tree => tree.normalize("NFC").toLowerCase() + "/");
  for (const [path, entry] of incoming) {
    const name = path.normalize("NFC").toLowerCase();
    if (retainedNames.has(name) || retainedTrees.some(tree => name.startsWith(tree))) {
      const previous = retained.get(path);
      if (!previous || previous.bytes !== entry.bytes || previous.sha256 !== entry.sha256) throw new Error("Candidate collides with retained file " + path);
    }
  }
  if (incoming.get(".nojekyll")?.bytes !== 0) throw new Error("Candidate requires an empty .nojekyll");
  const add = [...incoming.keys()].filter(path => !retained.has(path) && path !== "index.html");
  add.push(SITE_MANIFEST, "index.html");
  const remove = [...known.keys()].filter(path => !retained.has(path));
  const plan = { remove, add };
  assertStaticSiteInstallationPathsV1(destination, [...new Set([...remove, ...incoming.keys(), SITE_MANIFEST])]);
  const manifest = { path: SITE_MANIFEST, bytes: owned.length, sha256: pin };
  const expected = new Map([...retained, ...[...incoming].filter(([path]) => !retained.has(path)), [SITE_MANIFEST, manifest]]);
  const verifyAcceptance = async () => { if (acceptance) await verifyBimPagesAcceptanceV1(view, pin, baseline, baselinePin, destination, acceptance, signal); };
  const report = { destination, receiptSha256: pin, baselineSha256: baselinePin, ...(acceptance ? { acceptanceSha256: acceptance.sha256, buildSha256: acceptance.build.sha256 } : {}), remove: remove.length, add: add.length, retained: retained.size };
  if (!apply) {
    await requireIdleBimPagesCheckoutV1(destination);
    await checkCheckout(destination, baseline, known, signal); await verifyAcceptance(); return report;
  }
  return withStaticSitePublicationLockV1(destination, async (root: string) => {
    await requireIdleBimPagesCheckoutV1(root);
    await checkCheckout(root, baseline, known, signal);
    await verifyAcceptance();
    const { staged } = await prepareStaticSiteInstallationV1(root);
    try {
      let stagedCount = 0;
      for (const path of incoming.keys()) {
        signal?.throwIfAborted();
        const target = join(staged, path);
        await mkdir(dirname(target), { recursive: true });
        await view.copyFileTo(path, target, { root: staged, signal });
        stagedCount++;
        if (stagedCount % 100 === 0) console.log(`Verified and staged ${stagedCount} of ${incoming.size} candidate files`);
      }
      await writeFile(join(staged, SITE_MANIFEST), owned, { flag: "wx" });
      await readSitePromotionCandidateV1(staged, pin, signal);
      await checkCheckout(root, baseline, known, signal);
      await verifyAcceptance();
      console.log("Verified staged assets. Installing Pages release.");
      await installPreparedStaticSiteV1(root, plan, {
        signal,
        progress(done: number, total: number) { if (done === total || done % 100 === 0) console.log(`Installed ${done} of ${total} Pages entries`); },
        async verify() { await checkGit(root, baseline, signal); await checkInventory(root, expected, signal); await readSitePromotionCandidateV1(root, pin, signal); },
      });
    } catch (error) { await recoverStaticSite(root); throw error; }
    return report;
  });
}

if (import.meta.main) {
  const values = process.argv.slice(2);
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Pages operation cancelled"));
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    if (values[0] === "--recover") {
      const [, destination, extra] = values;
      if (!destination || extra) throw new Error("Usage: pages-install.ts --recover CHECKOUT");
      console.log(JSON.stringify({ recovered: await recoverBimPagesCheckoutV1(destination, controller.signal) }));
    } else if (values[0] === "--seal") {
      const [, candidate, component, extra] = values;
      if (!candidate || !component || extra) throw new Error("Usage: pages-install.ts --seal CANDIDATE COMPONENT_SHA256");
      console.log(JSON.stringify(await sealBimPagesCandidateV1(candidate, component, controller.signal)));
    } else {
      const [candidate, destination, baseline, baselinePin, pin, mode, evidencePath, evidencePin, buildPath, buildPin, extra] = values;
      const acceptanceArgs = [evidencePath, evidencePin, buildPath, buildPin];
      if (!candidate || !destination || !baseline || !baselinePin || !pin || !["--plan", "--check", "--apply"].includes(mode ?? "") || extra || (mode === "--plan" ? acceptanceArgs.some(Boolean) : !acceptanceArgs.every(Boolean))) {
        throw new Error("Usage: pages-install.ts CANDIDATE CHECKOUT BASELINE BASELINE_SHA256 RECEIPT_SHA256 --plan | --check|--apply EVIDENCE_JSON EVIDENCE_SHA256 GUARDED_BUILD_JSON GUARDED_BUILD_SHA256 (complete acceptance required for check and apply)");
      }
      const acceptance = evidencePath && evidencePin && buildPath && buildPin ? { path: evidencePath, sha256: evidencePin, build: { path: buildPath, sha256: buildPin } } : undefined;
      console.log(JSON.stringify(await installBimPages(candidate, destination, baseline, baselinePin, pin, mode === "--apply", controller.signal, acceptance)));
    }
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}
