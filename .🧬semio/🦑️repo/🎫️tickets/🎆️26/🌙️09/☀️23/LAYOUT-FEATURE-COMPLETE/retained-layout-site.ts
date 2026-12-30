/** 🧰️ Repackages the retained Layout host and the exact managed guest as a private site candidate. */
import { createHash } from "node:crypto";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import retained from "./retained-layout-inputs.json" with { type: "json" };

const workspace = await realpath(process.cwd());
const framework = join(workspace, "🧰️framework");
const os = join(framework, "🛍️products/💻️os/🔨️modules");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const processPort = join(framework, "🔨️modules/🏃️process/📦️packages/🟦️typescript");
const browser = join(os, "🔌️plugin/🌐️browser-bundle/📦️distribution");
const siteArea = join(os, "🧑‍💻dev/🌐️site");
const { Script, ScriptRouter } = await import(join(processPort, "🧭️routing/🟦️.ts"));
const { collectArtifactFiles } = await import(join(processPort, "📦️artifacts/🗂️files/🟦️.ts"));
const { scriptCompilerAdmissionControlV1 } = await import(join(processPort, "🏗️build/🎟️capacity/🟦️.ts"));
const { createBuildBootstrapCapabilitiesV1 } = await import(join(library, "🏗️build/📥️caller/📤️child/🟦️.ts"));
const { runWorkspaceScriptMain } = await import(join(library, "🚨️policy/🧭️entrypoints/🟦️.ts"));
const { issueRepositoryScriptProvidersV1 } = await import(join(library, "🏃️process/🔌️providers/🟦️.ts"));
const { withViteArtifactV1 } = await import(join(library, "⚡️caching/🌐️vite/💾️storage/🟦️.ts"));
const { withRepositoryCacheStoreV1 } = await import(join(library, "📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
const { withRepositoryArtifactV1, withRepositoryArtifactTaskV1 } = await import(join(library, "📦️packages/🟦️typescript/📦️artifacts/🟦️.ts"));
const { withPlaygroundSessionV1 } = await import(join(os, "🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts"));
const { productionBrowserSources, selectProductionBrowserComponents } = await import(join(os, "🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts"));
const { copyBrowserArtifacts } = await import(join(browser, "🟦️.ts"));
const { browserCoreName, gzipCoreSuffix } = await import(join(browser, "🗜️cores/🟦️.ts"));
const { publishSiteCandidateV1, SITE_MANIFEST } = await import(join(siteArea, "📤️publication/🟦️.ts"));
const { readComponentReceiptV1 } = await import(join(os, "🔌️plugin/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🟦️.ts"));

const baseline = resolve(workspace, "../layout.semio-tech.com");
const artifactMarker = ".semio-artifact.json";
const componentReceipt = "🧾️receipt.json";
const guestEvidence = [componentReceipt, "🧾️sources.json", "🧾️transpile.json"];
const ticket = await realpath(import.meta.dirname);
type ManifestFile = Readonly<{ path: string; bytes: number; sha256: string }>;
type RetainedHost = Readonly<{
  marker: string;
  files: readonly string[];
  source: (file: string) => string;
  recheck: () => Promise<void>;
}>;

/** 🧾️ Hashes a regular file with bounded streaming reads. */
async function digest(path: string, signal: AbortSignal, gunzip = false): Promise<string> {
  const stat = await lstat(path);
  if (!stat.isFile() || await realpath(path) !== path) throw Error(`Regular exact file required: ${path}`);
  const hash = createHash("sha256");
  const source = createReadStream(path, { signal });
  if (gunzip) {
    const sink = new Writable({ write(chunk, _encoding, done) { hash.update(chunk); done(); } });
    await pipeline(source, createGunzip(), sink, { signal });
  } else {
    for await (const chunk of source) hash.update(chunk);
  }
  return hash.digest("hex");
}

/** 🔐️ Reads and verifies one bounded metadata document from the same bytes. */
async function metadata(path: string, expected?: string): Promise<unknown> {
  const info = await lstat(path);
  if (!info.isFile() || info.size > 1024 * 1024 || await realpath(path) !== path) throw Error("Finite regular metadata file required");
  const bytes = await readFile(path);
  if (bytes.length > 1024 * 1024 || (expected && createHash("sha256").update(bytes).digest("hex") !== expected)) throw Error(`Pinned metadata changed: ${path}`);
  return JSON.parse(bytes.toString("utf8"));
}

/** 🛤️ Recognizes canonical relative inventory paths before opening or copying files. */
function inventoryPath(path: unknown): path is string {
  return typeof path === "string" && !/[\\:\x00-\x1f]/u.test(path) && path.split("/").every(part => part && part !== "." && part !== "..");
}

/** 📋️ Reads the site publisher's receipt and rejects ambiguous inventory. */
async function manifest(path: string, expected?: string): Promise<Map<string, ManifestFile>> {
  const { version, files } = await metadata(path, expected) as { version: number; files: ManifestFile[] };
  if (version !== 1 || !Array.isArray(files)) throw Error("Versioned site receipt required");
  const entries = new Map<string, ManifestFile>();
  for (const file of files) {
    if (!inventoryPath(file.path) || entries.has(file.path) || !/^[a-f0-9]{64}$/.test(file.sha256) || !Number.isSafeInteger(file.bytes) || file.bytes < 0) throw Error("Complete site receipt row required");
    entries.set(file.path, file);
  }
  return entries;
}

/** 📦️ Reconstructs Vite custody from the installed site inventory and the pinned raw shell. */
async function installedHost(generated: string, before: ReadonlyMap<string, ManifestFile>, signal: AbortSignal): Promise<RetainedHost> {
  const markerPath = join(baseline, artifactMarker);
  if (before.get(artifactMarker)?.sha256 !== retained.hostMarkerSha256) throw Error("The installed site receipt does not bind the retained Vite marker");
  const marker = await metadata(markerPath, retained.hostMarkerSha256) as { version: number; owner: string; files: unknown[] };
  if (marker.version !== 1 || marker.owner !== retained.hostOwner || !Array.isArray(marker.files) ||
      marker.files.length !== retained.hostFiles || !marker.files.every(inventoryPath) ||
      new Set(marker.files).size !== marker.files.length || marker.files.includes(artifactMarker)) {
    throw Error("Exact retained Vite inventory required in the installed site");
  }
  const shellPaths = new Set(retained.generatedShellPaths);
  if (![...shellPaths].every(path => marker.files.includes(path))) throw Error("The retained Vite inventory does not declare every raw shell");
  const shell = join(generated, "retained-layout-shell.html");
  if (await digest(shell, signal) !== retained.shellSha256) throw Error("Retained raw shell changed");
  return {
    marker: retained.hostMarkerSha256,
    files: marker.files as string[],
    source: file => shellPaths.has(file) ? shell : join(baseline, file),
    recheck: async () => {
      const current = await digest(markerPath, signal);
      const receipt = await digest(join(baseline, SITE_MANIFEST), signal);
      if (current !== retained.hostMarkerSha256 || receipt !== retained.baselineManifestSha256) throw Error("Installed host evidence changed during staging");
    },
  };
}

/** 🧬️ Copies one exact declared file and verifies the bytes that enter the candidate. */
async function stageFile(from: string, to: string, expected: string, signal: AbortSignal, bytes?: number): Promise<void> {
  if (to.length > 256 || !(await lstat(from)).isFile() || await realpath(from) !== from) throw Error(`Exact retained source required: ${from}`);
  signal.throwIfAborted();
  await mkdir(dirname(to), { recursive: true });
  await copyFile(from, to, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
  if ((bytes !== undefined && (await lstat(to)).size !== bytes) || await digest(to, signal) !== expected) throw Error(`Retained staged file changed: ${from}`);
}

/** 🪞️ Reports candidate differences against the independently published baseline inventory. */
function siteDifferences(before: ReadonlyMap<string, ManifestFile>, after: ReadonlyMap<string, ManifestFile>): string[] {
  return [...new Set([...before.keys(), ...after.keys()])].filter(path =>
    before.get(path)?.sha256 !== after.get(path)?.sha256 || before.get(path)?.bytes !== after.get(path)?.bytes
  ).sort();
}

/** 🧱️ Opens the original host and guest under their published repository owners. */
class CandidateScript extends Script {
  async run(args: string[]): Promise<void> {
    const verifyBaseline = args[0] === "--verify-baseline";
    const freshReceipt = /^--guest-receipt=([a-f0-9]{64})$/u.exec(args[0] ?? "")?.[1];
    const hostSource = args[1] === "--host-source=installed" ? "installed" : "vite";
    if ((!verifyBaseline && !freshReceipt) || args.length > 2 || (args.length === 2 && hostSource !== "installed")) {
      throw Error("candidate (--verify-baseline | --guest-receipt=<sha256>) [--host-source=installed]");
    }
    if (freshReceipt === retained.baselineGuestReceiptSha256) throw Error("A fresh candidate requires a guest receipt distinct from the baseline");
    const expectedReceipt = verifyBaseline ? retained.baselineGuestReceiptSha256 : freshReceipt!;
    const control = scriptCompilerAdmissionControlV1(this.invocation, "layout:retained-candidate", 0);
    const signal = control.signal;
    const baselineManifest = join(baseline, SITE_MANIFEST);
    const before = await manifest(baselineManifest, retained.baselineManifestSha256);
    const generated = join(ticket, "🗑️generated");
    await mkdir(generated, { recursive: true });
    if (await realpath(generated) !== generated) throw Error("Private ticket output directory required");
    const candidate = await mkdtemp(join(generated, "l-"));
    const build = await mkdtemp(join(generated, "b-")), output = join(candidate, "site");
    try {
      const owned = await withPlaygroundSessionV1(workspace, this.invocation, retained.variant, async (session, projection) => {
        const playground = projection.playgrounds.find((row: { variant: string }) => row.variant === retained.variant);
        if (!playground?.devContribution) throw Error("Published Layout contribution required");
        const plan = selectProductionBrowserComponents(session, retained.variant, playground.pluginId, projection.entries, retained.profile);
        const component = plan.components.find((row: { pluginId: string }) => row.pluginId === retained.variant);
        if (!component) throw Error("Published Layout component required");
        const sources = productionBrowserSources(workspace, plan, undefined, true);
        const matching = sources.filter((row: { root: string }) => row.root === resolve(row.root, "..", component.directoryName));
        if (matching.length !== 1 || !matching[0].shimDirectory) throw Error("One exact Layout component with Preview 2 shims required");
        const source = matching[0];
        const stage = (host: RetainedHost) =>
          withRepositoryCacheStoreV1(workspace, "products", this.invocation, control, async store =>
            withRepositoryArtifactV1({ workspace, invocation: this.invocation, storage: store.storage, control: store.control, request: {
              version: 1, path: source.root, owner: source.owner, maximumBytes: 512 * 1024 * 1024, maximumFiles: 512,
            } }, reader => withRepositoryArtifactTaskV1(reader, this.invocation, async guest => {
              const prefix = source.destination + "/";
              const hostMarker = host.marker;
              const receiptPath = join(guest.path, componentReceipt);
              if (!guestEvidence.every(file => guest.files.includes(file)) || await digest(receiptPath, signal) !== expectedReceipt) throw Error("The managed Layout guest does not hold the expected receipt");
              const receipt = readComponentReceiptV1(receiptPath);
              const guestReceipts: Record<string, string> = {};
              for (const file of guestEvidence) guestReceipts[file] = await digest(join(guest.path, file), signal);
              const guestCores: Record<string, string> = {};
              for (const file of guest.files) {
                if (browserCoreName.test(file)) guestCores[prefix + file + gzipCoreSuffix] = await digest(join(guest.path, file), signal);
              }
              if (!Object.keys(guestCores).length) throw Error("The managed Layout guest has no component cores");
              const shellPaths = new Set(retained.generatedShellPaths);
              let hostFiles = 0;
              for (const file of host.files) {
                signal.throwIfAborted();
                if (file.startsWith(prefix)) continue;
                if (!inventoryPath(file)) throw Error(`Invalid retained host inventory path: ${file}`);
                const entry = shellPaths.has(file) ? undefined : before.get(file);
                const expected = shellPaths.has(file) ? retained.shellSha256 : entry?.sha256;
                if (!expected) throw Error(`Retained host file lacks a source receipt: ${file}`);
                await stageFile(host.source(file), join(build, file), expected, signal, entry?.bytes);
                hostFiles++;
              }
              console.log(`Verified and staged ${hostFiles} retained host files`);
              const guestFiles = await copyBrowserArtifacts(build, [source], { gzipComponentCores: true, signal, progress: path => {
                if (path.endsWith(".gz.bin")) console.log(`Packed ${path}`);
              } });
              const files = [...(await collectArtifactFiles(build, signal)).keys()].sort();
              if (files.length !== hostFiles + guestFiles) throw Error("Candidate build inventory is inconsistent");
              await writeFile(join(build, artifactMarker), JSON.stringify({ version: 1, owner: retained.hostOwner, files }) + "\n", { flag: "wx" });
              const stagedFiles = new Set(files);
              for (const [file, entry] of before) {
                if (!file.startsWith("renderer-modules/package-assets/") || stagedFiles.has(file)) continue;
                await stageFile(join(baseline, file), join(build, file), entry.sha256, signal, entry.bytes);
              }
              await host.recheck();
              await guest.recheck();
              return { prefix, hostMarker, hostFiles, guestFiles, guestOwner: source.owner, guestReceipts, guestCores, guestSourceTreeDigest: receipt.sourceTreeDigest, guestWasmSha256: receipt.wasmSha256, contribution: playground.devContribution };
            })));
        if (hostSource === "installed") return stage(await installedHost(generated, before, signal));
        return withViteArtifactV1(workspace, retained.profile, retained.hostOwner, this.invocation, control, async host => {
          const marker = await digest(join(host.path, artifactMarker), signal);
          if (marker !== retained.hostMarkerSha256 || host.files.length !== retained.hostFiles) throw Error("Retained Vite build changed");
          return stage({ marker, files: host.files, source: file => join(host.path, file), recheck: async () => { await host.recheck(); } });
        });
      });
      const { loadDevContribution, resolveDevContributionFile } = await import(join(os, "🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts"));
      const contribution = loadDevContribution(workspace, { devContribution: owned.contribution });
      if (!contribution?.site) throw Error("Layout site declaration required");
      const sitePath = resolveDevContributionFile(workspace, contribution.site, contribution.ownerRoot);
      const site = JSON.parse(await readFile(sitePath, "utf8"));
      const report = await publishSiteCandidateV1({ buildOutput: build, siteRoot: dirname(sitePath), site, destination: output, signal,
        progress: (_file: string, completed: number, total: number) => { if (completed % 50 === 0 || completed === total) console.log(`Published ${completed}/${total} candidate files`); } });
      const candidateManifest = join(output, SITE_MANIFEST);
      const after = await manifest(candidateManifest);
      const differences = siteDifferences(before, after);
      const guestPrefix = owned.prefix as string;
      const allowed = new Set([artifactMarker, ...retained.generatedShellPaths]);
      const unapproved = differences.filter(path => !path.startsWith(guestPrefix) && !allowed.has(path));
      if (unapproved.length) throw Error(`Publication changed verified host files: ${unapproved.join(", ")}`);
      for (const [file, hash] of Object.entries(owned.guestCores)) {
        if (await digest(join(output, file), signal, true) !== hash) throw Error(`Candidate component core changed during packaging: ${file}`);
        if (verifyBaseline && await digest(join(baseline, file), signal, true) !== hash) throw Error(`Baseline uses a different component core: ${file}`);
      }
      if (verifyBaseline) {
        const replayDifferences = differences.filter(path => !retained.generatedShellPaths.includes(path) && !(path in owned.guestCores));
        if (replayDifferences.length) throw Error(`Baseline replay changed preserved files: ${replayDifferences.join(", ")}`);
      }
      const candidateManifestSha256 = await digest(candidateManifest, signal);
      if (verifyBaseline && !differences.length && candidateManifestSha256 !== retained.baselineManifestSha256) throw Error("Baseline replay receipt digest changed");
      for (const file of guestEvidence) {
        const published = after.get(guestPrefix + file);
        if (published?.sha256 !== owned.guestReceipts[file]) throw Error(`Candidate lost managed guest evidence: ${file}`);
      }
      const record = { version: 1, verifyBaseline, hostSource, baseline: retained.baselineManifestSha256, ...owned, candidateManifestSha256, differences, files: report.files.length, bytes: report.totalBytes };
      await writeFile(join(candidate, "candidate.json"), JSON.stringify(record, null, 2) + "\n", { flag: "wx" });
      console.log(JSON.stringify({ candidate: output, receipt: candidateManifestSha256, files: report.files.length, differences: differences.length }));
    } catch (error) {
      await rm(candidate, { recursive: true, force: true });
      throw error;
    } finally {
      await rm(build, { recursive: true, force: true });
    }
  }
}

const args = process.argv.slice(2);
const router = new ScriptRouter(ticket, workspace).register("candidate", CandidateScript);
await runWorkspaceScriptMain(router, {
  freshCapabilities: async () => {
    issueRepositoryScriptProvidersV1(process.env);
    return createBuildBootstrapCapabilitiesV1(workspace, args, { ...process.env, SEMIO_BUILD_MODE: retained.profile });
  },
});
