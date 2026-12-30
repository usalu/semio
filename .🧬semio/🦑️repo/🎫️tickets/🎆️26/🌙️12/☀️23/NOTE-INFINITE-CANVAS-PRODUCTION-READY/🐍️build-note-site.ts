import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, join, relative } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";
import { browserMatrixProblems, coldEditorProblems, evidenceFile, proofOfConceptProblems, releaseBrowserMatrixFile, releaseColdEditorFile, releaseEvidenceDirectory, releaseJourneys, releaseProblems, siteFingerprint } from "./📦️site-evidence.mjs";
import { deployProofOfConceptSite, deployVerifiedSite, pagesOfflineAssets, sealSiteInventory, verifySiteInventory } from "./📦️site-deploy.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";

/** 🌍️ Graph-free production build of the note site for a plain static host at the domain root (note.semio-tech.com).
 * Usage from the workspace root, after `🐍️activate-note-native.ts <profile>` wrote the session: `repo tools exec --light node -- --max-old-space-size=2700 --experimental-transform-types <this file> build prototype|release`
 * builds and audits into `🗑️generated/site` for release or `site-prototype` for local checks.
 * `... publish [artifact]` copies the release into the deploy checkout once the required browser journeys pass on its fingerprint.
 * Serve it for the journeys with `python3 -m http.server 6081 --bind 127.0.0.1 -d <ticket>/🗑️generated/site`.
 * @see ./📓️note-verify.md */

const [command, profile = "prototype"] = process.argv.slice(2);
const root = process.cwd(), generated = fileURLToPath(new URL("🗑️generated", import.meta.url));
const prototype = command === "stage-proof-of-concept" || (command === "build" && profile === "prototype");
const site = join(generated, prototype ? "site-prototype" : "site");
const target = join(dirname(root), "note.semio-tech.com"), domain = "note.semio-tech.com";
const files = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
  const path = join(directory, entry.name);
  if (entry.isDirectory()) return files(path);
  if (!entry.isFile()) throw new Error(`expected a regular build file at ${path}`);
  return [path];
});
function fingerprint(directory: string): string {
  return siteFingerprint((function* () {
    for (const path of files(directory)) {
      const name = relative(directory, path);
      if (name !== evidenceFile) yield [name.replaceAll("\\", "/"), readFileSync(path)];
    }
  })());
}

function audit(site: string): string[] {
  const problems: string[] = [];
  for (const name of ["index.html", "404.html", "favicon.ico", "🧶️bundles", "CNAME", ".nojekyll"]) if (!existsSync(join(site, name))) problems.push(`missing ${name}`);
  const secrets = /-----BEGIN [A-Z ]*PRIVATE KEY-----|sk-ant-[A-Za-z0-9_-]{20,}|ghp_[A-Za-z0-9]{30,}|AKIA[0-9A-Z]{16}/u;
  let total = 0;
  for (const path of files(site)) {
    const name = relative(site, path), size = statSync(path).size;
    total += size;
    if (size > 100 * 2 ** 20) problems.push(`over 100 MB: ${name}`);
    else if (size > 25 * 2 ** 20) console.log(`over 25 MB: ${name} (${(size / 2 ** 20).toFixed(1)} MB)`);
    if (name.endsWith(".map")) problems.push(`source map: ${name}`);
    const stored = readFileSync(path), bytes = (stored[0] === 0x1f && stored[1] === 0x8b ? gunzipSync(stored) : stored).toString("latin1");
    if (bytes.includes(homedir()) || bytes.includes(Buffer.from(root).toString("latin1"))) problems.push(`machine path in ${name}`);
    if (secrets.test(bytes)) problems.push(`secret-like text in ${name}`);
  }
  if (total > 2 ** 30) problems.push("site over 1 GB");
  const page = existsSync(join(site, "index.html")) ? readFileSync(join(site, "index.html"), "utf8") : "";
  if (!page.includes("<title>semio note</title>") || !page.includes('name="description"')) problems.push("index.html misses its title or description");
  if (/<html[^>]*\slang=/u.test(page)) problems.push("index.html assumes a language");
  for (const [, link] of page.matchAll(/(?:src|href)="([^"]+)"/gu)) {
    const path = decodeURIComponent(link.split(/[?#]/u)[0]!);
    if (path && !/^([a-z]+:|\/\/)/u.test(link) && !existsSync(join(site, path))) problems.push(`linked but missing: ${path}`);
  }
  console.log(`site: ${files(site).length} files, ${(total / 2 ** 20).toFixed(1)} MB`);
  return problems;
}

/** 🏗️ Builds and audits a static site in its unpublished directory. */
async function buildSite(site: string, profile: "prototype" | "release"): Promise<void> {
  delete process.env.S_DATA_DIR;
  Object.assign(process.env, { SEMIO_PLUGIN: "note", SEMIO_PLUGIN_CATALOG: join(generated, "catalog"), SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: profile, NODE_ENV: "production", VITE_SEMIO_PLUGIN: "note", VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.note.note@1/*#editor", S_LOCAL_ONLY: "1", S_HUB_URL: "" });
  const { repositoryCachePartitionRootDataV1 } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts")).href);
  process.env.SEMIO_VITE_CACHE_DIRECTORY = join(repositoryCachePartitionRootDataV1(root, "products"), "vite", "note-site");
  const { build } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
  await build({ mode: profile, configFile: join(root, "✏️s/🧑‍💻dev/🎭️variants/🗒️note/🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", base: "/", build: { outDir: site, emptyOutDir: true, sourcemap: false } });
  for (const path of files(site)) if (path.endsWith("sources.json")) rmSync(path);
  const { shardWorkerSource } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts")).href);
  const workers = files(site).filter(path => path.endsWith("shard-worker.js"));
  if (workers.length !== 1) throw new Error(`expected one shard worker, found ${workers.length}`);
  writeFileSync(workers[0]!, shardWorkerSource());
  const { ensurePreview2ShimVendorAt } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts")).href);
  const clocks = files(site).filter(path => path.endsWith("preview2-shim/clocks.js"));
  if (clocks.length !== 1) throw new Error(`expected one preview2 shim, found ${clocks.length}`);
  ensurePreview2ShimVendorAt(dirname(clocks[0]!), root);
  writeFileSync(join(site, "CNAME"), `${domain}\n`);
  writeFileSync(join(site, ".nojekyll"), "");
  const { staticOfflineRegistrationV1, staticOfflineWorkerV1 } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs")).href);
  writeFileSync(join(site, "offline-register.js"), staticOfflineRegistrationV1("/offline-worker.js", "[data-semio-os-ready]"));
  const index = join(site, "index.html");
  const html = readFileSync(index, "utf8");
  if (!html.includes("</body>")) throw new Error("site has no body for offline registration");
  writeFileSync(index, html.replace("</body>", '<script type="module" src="/offline-register.js"></script></body>'));
  const assets = pagesOfflineAssets(site);
  console.log(`offline inventory: ${assets.length} files, ${assets.reduce((total, asset) => total + asset.bytes, 0)} bytes; staging concurrency 2`);
  writeFileSync(join(site, "offline-worker.js"), staticOfflineWorkerV1(assets, fingerprint(site)));
  const problems = audit(site);
  if (problems.length) throw new Error(`site audit failed:\n${problems.slice(0, 40).join("\n")}`);
  sealSiteInventory(site, profile);
}

if (command === "build") {
  if (profile !== "prototype" && profile !== "release") throw new Error("profile: prototype or release");
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "s-"));
  const staged = join(work, "next"), previous = join(work, "previous");
  try {
    await buildSite(staged, profile);
    if (existsSync(site)) renameSync(site, previous);
    try {
      renameSync(staged, site);
    } catch (error) {
      if (existsSync(previous)) renameSync(previous, site);
      throw error;
    }
    rmSync(previous, { recursive: true, force: true });
  } finally {
    if (!existsSync(previous)) rmSync(work, { recursive: true, force: true });
  }
  console.log(`built ${profile} site at ${site}`);
} else if (command === "stage-proof-of-concept") {
  const { artifact } = verifySiteInventory(site, "prototype");
  const matrix = JSON.parse(readFileSync(join(generated, "browser-matrix.json"), "utf8"));
  const problems = [...proofOfConceptProblems(artifact, matrix), ...audit(site)];
  if (problems.length) throw new Error(problems.join("\n"));
  if (!existsSync(join(target, ".git"))) throw new Error(`${target} is not the deploy checkout`);
  deployProofOfConceptSite(site, target, generated, artifact);
  console.log(`staged proof of concept ${artifact} in ${target}`);
} else if (command === "publish") {
  if (process.argv.length > 4) throw new Error("usage: publish [artifact]");
  const revision = releaseBrowserRevision();
  const identity = join(site, evidenceFile);
  if (!existsSync(identity)) throw new Error("no release artifact is ready. Build the release site first.");
  const verify = join(generated, releaseEvidenceDirectory);
  const reports = existsSync(verify) ? readdirSync(verify).map(name => join(verify, name, "report.json")).filter(existsSync).map(path => JSON.parse(readFileSync(path, "utf8"))) : [];
  const { artifact } = verifySiteInventory(site, "release", process.argv[3]);
  const browserMatrix = join(generated, releaseBrowserMatrixFile);
  const rows = existsSync(browserMatrix) ? JSON.parse(readFileSync(browserMatrix, "utf8")) : [];
  const coldEditor = join(generated, releaseColdEditorFile);
  const transfer = existsSync(coldEditor) ? JSON.parse(readFileSync(coldEditor, "utf8")) : null;
  const missingEvidence = [
    ...releaseProblems(artifact, releaseJourneys, reports, revision),
    ...browserMatrixProblems(artifact, rows, revision),
    ...coldEditorProblems(artifact, transfer, revision),
  ];
  if (missingEvidence.length) throw new Error(missingEvidence.join("\n"));
  const problems = audit(site);
  if (problems.length) throw new Error(problems.join("\n"));
  if (revision !== releaseBrowserRevision()) throw new Error("Browser harness changed while verifying publication evidence");
  if (!existsSync(join(target, ".git"))) throw new Error(`${target} is not the deploy checkout`);
  deployVerifiedSite(site, target, generated, artifact);
  console.log(`copied verified site ${artifact} to ${target}`);
} else throw new Error("usage: build prototype|release | stage-proof-of-concept | publish [artifact]");
