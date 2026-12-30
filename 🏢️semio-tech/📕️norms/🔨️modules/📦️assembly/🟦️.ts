/** 📦️ Assembles the one publishable directory of the norms site: the bundled pages, then the runtime modules with compressed cores and their catalog. */
import { createHash } from "node:crypto";
import { cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, renameSync, rmdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { acquireResourceLease } from "../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import { verifyBrowserReceiptV1, type BrowserReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { copyBrowserArtifacts, type BrowserArtifactSource } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts";
import { normsSiteResourceV1 } from "../🔍️site-check/🟦️.ts";
import { NORMS_MODULES_ROUTE, NORMS_SITE_CATALOG_PATH, parseNormsSiteCatalogV1, type NormsSiteCatalogV1 } from "../🧾️site-catalog/🟦️.ts";
import { NORMS_SITE_CONFIGURATION_FILE } from "../📰️notice/🟦️.ts";
import { normsPageHtml } from "../🖼️preview/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

export type NormsSiteModule = Readonly<{ pluginId: string; directory: string }>;
type NormsAssemblyOptions = Readonly<{ leaseDirectory: string; signal?: AbortSignal; progress?: (file: string) => void; finalize?: (candidate: string) => void | Promise<void> }>;
const assemblyPolicy = schema.definitions.AssemblyPolicy.const;

/** 🧭️ Resolves each catalog entry from its owned deployment source, independently of source order. */
export function normsSiteModules(components: readonly Readonly<{ pluginId: string; directory: string; owner: string }>[], sources: readonly BrowserArtifactSource[]): NormsSiteModule[] {
  return components.map((component) => {
    const matches = sources.filter((source) => source.owner === component.owner && basename(source.root) === component.directory && basename(source.destination) === component.directory);
    if (matches.length !== 1) throw new Error(`${component.pluginId}: expected one owned deployment source`);
    return { pluginId: component.pluginId, directory: matches[0]!.destination };
  });
}

/** 🔐️ Verifies the selected source-cut modules against their owned browser receipts. */
export async function verifyNormsModuleRoot(root: string, components: readonly Readonly<{ pluginId: string; packageName: string; directory: string; owner: string }>[]): Promise<void> {
  if (!isAbsolute(root) || resolve(root) !== root || basename(root) !== "modules" || basename(dirname(root)) !== "release" || basename(dirname(dirname(root))) !== "browser") throw new Error("An absolute release source-cut module root is required");
  const cut = basename(dirname(dirname(dirname(root))));
  if (!/^[a-f0-9]{64}$/u.test(cut) || basename(dirname(dirname(dirname(dirname(root))))) !== "c") throw new Error("A source-cut digest is required");
  for (const component of components) {
    if (!component.directory || basename(component.directory) !== component.directory) throw new Error("A module directory name is required");
    const directory = join(root, component.directory), marker = JSON.parse(readFileSync(join(directory, ".semio-artifact.json"), "utf8"));
    const receipt = JSON.parse(readFileSync(join(root, ".r", component.directory, "receipt.json"), "utf8")) as BrowserReceiptV1;
    if (marker.version !== 1 || marker.owner !== component.owner || !Array.isArray(marker.files) || !receipt.identity || receipt.identity.owner !== component.owner || receipt.identity.plugin !== component.pluginId || receipt.identity.package !== component.packageName || receipt.identity.profile !== "release" || receipt.identity.sourceCutDigest !== cut) throw new Error(`${component.pluginId}: browser receipt identity mismatch`);
    if (marker.files.some((file: unknown) => typeof file !== "string" || !file || file.startsWith("/") || file.includes("\\") || file.includes(":") || file.split("/").some((part: string) => !part || part === "." || part === ".."))) throw new Error(`${component.pluginId}: invalid browser artifact path`);
    const files = new Map<string, string>(marker.files.map((file: string) => [file, join(directory, file)]));
    if (files.size !== marker.files.length || !await verifyBrowserReceiptV1(files, receipt, receipt.identity)) throw new Error(`${component.pluginId}: browser receipt does not match its module`);
  }
}

/** 🗂️ The compressed cores of one published module, relative to the plugin route. */
function moduleCores(route: string, directory: string): { path: string; bytes: number }[] {
  return readdirSync(join(route, directory)).filter((name) => name.endsWith(".wasm.gz.bin")).sort().map((name) => ({ path: `${directory}/${name}`, bytes: statSync(join(route, directory, name)).size }));
}

/** 🧱️ Confirms that an existing directory belongs to generated Norms publication. */
function existingNormsSite(output: string): boolean {
  const site = lstatSync(output, { throwIfNoEntry: false });
  if (!site) return false;
  if (!site.isDirectory()) throw new Error(`The Norms assembly destination must be a physical directory: ${output}`);
  if (lstatSync(join(output, assemblyPolicy.checkoutMarker), { throwIfNoEntry: false })) throw new Error(`Assemble Norms in a staging directory outside the Pages checkout: ${output}`);
  const owns = [assemblyPolicy.ownerFile, assemblyPolicy.domainFile, "index.html", NORMS_SITE_CATALOG_PATH].every((file) => lstatSync(join(output, file), { throwIfNoEntry: false })?.isFile());
  if (!owns || readFileSync(join(output, assemblyPolicy.domainFile), "utf8").trim() !== schema.definitions.Policy.const.host) throw new Error(`The directory is not an assembled Norms site: ${output}`);
  return true;
}

/** 🏗️ Builds an isolated candidate from the pages and artifact sources. */
async function writeNormsCandidate(bundle: string, output: string, sources: readonly BrowserArtifactSource[], modules: readonly NormsSiteModule[], signal: AbortSignal, progress?: (file: string) => void): Promise<NormsSiteCatalogV1> {
  cpSync(bundle, output, { recursive: true });
  rmSync(join(output, "🌐️.html"), { force: true });
  await copyBrowserArtifacts(output, sources, { gzipComponentCores: true, signal, ...(progress ? { progress } : {}) });
  for (const name of readdirSync(output, { recursive: true, encoding: "utf8" })) if (name.endsWith(".d.ts")) rmSync(join(output, name));
  for (const name of readdirSync(output, { recursive: true, encoding: "utf8" }).sort().reverse()) if (statSync(join(output, name)).isDirectory() && readdirSync(join(output, name)).length === 0) rmdirSync(join(output, name));
  writeFileSync(join(output, ".nojekyll"), "");
  writeFileSync(join(output, NORMS_SITE_CONFIGURATION_FILE), `${JSON.stringify(schema.definitions.SiteConfiguration.default, null, 2)}\n`);
  const route = join(output, NORMS_MODULES_ROUTE);
  const catalog: NormsSiteCatalogV1 = { version: 1, modules: modules.map(({ pluginId, directory }) => {
    const files = moduleCores(route, basename(directory));
    if (files.length === 0) throw new Error(`${pluginId}: no core published`);
    return { pluginId, files };
  }) };
  writeFileSync(join(output, NORMS_SITE_CATALOG_PATH), `${JSON.stringify(parseNormsSiteCatalogV1(catalog))}\n`);
  const html = readFileSync(join(output, "index.html"), "utf8");
  writeFileSync(join(output, "index.html"), normsPageHtml(html));
  writeFileSync(join(output, "404.html"), normsPageHtml(html, true));
  return catalog;
}

/** 📤️ Completes the candidate before swapping the generated publication under its destination lease. */
export async function assembleNormsSite(bundle: string, output: string, sources: readonly BrowserArtifactSource[], modules: readonly NormsSiteModule[], options: NormsAssemblyOptions): Promise<NormsSiteCatalogV1> {
  const signal = options.signal ?? new AbortController().signal;
  signal.throwIfAborted();
  if (!existsSync(join(bundle, "index.html"))) throw new Error(`No bundled pages in ${bundle}`);
  output = resolve(output);
  if (dirname(output) === output) throw new Error("A dedicated Norms assembly destination is required");
  mkdirSync(dirname(output), { recursive: true });
  const parent = realpathSync(dirname(output));
  output = join(parent, basename(output));
  existingNormsSite(output);
  const identifier = createHash("sha256").update(output).digest("hex").slice(0, 16);
  const previous = join(parent, `.nx-${identifier}`);
  const lease = await acquireResourceLease({ directory: options.leaseDirectory, resource: normsSiteResourceV1(output), mode: "exclusive", signal });
  try {
    let existing = existingNormsSite(output);
    if (existingNormsSite(previous)) {
      if (existing) rmSync(previous, { recursive: true });
      else { renameSync(previous, output); existing = true; }
    }
    const candidate = mkdtempSync(join(parent, ".ns-"));
    try {
      const catalog = await writeNormsCandidate(bundle, candidate, sources, modules, signal, options.progress);
      signal.throwIfAborted();
      await options.finalize?.(candidate);
      signal.throwIfAborted();
      if (!existingNormsSite(candidate) || existingNormsSite(output) !== existing) throw new Error("The Norms publication changed during assembly");
      if (existing) renameSync(output, previous);
      try { renameSync(candidate, output); }
      catch (error) {
        if (existing) {
          try { renameSync(previous, output); }
          catch (restore) { throw new AggregateError([error, restore], `Previous Norms release retained at ${previous}`); }
        }
        throw error;
      }
      if (existing) rmSync(previous, { recursive: true });
      return catalog;
    } finally { rmSync(candidate, { recursive: true, force: true }); }
  } finally { lease.release(); }
}
