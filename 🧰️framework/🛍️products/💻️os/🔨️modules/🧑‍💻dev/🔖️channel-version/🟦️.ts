import { CHANNEL_VERSION_PIN_PATH, channelVersionCensusRoots, type ChannelVersionSourceViewV1 } from "./🔍️census/🟦️.ts";
import { admitChannelVersionContributionPathV1, admitChannelVersionContributionsV1, type ChannelVersionConsumerV1, type ChannelVersionContributionOwnerV1 } from "./📣️contributions/🟦️.ts";
import { runToolSyncV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
export { admitChannelVersionContributionsV1 } from "./📣️contributions/🟦️.ts";
export type { ChannelVersionConsumerV1, ChannelVersionContributionOwnerV1 } from "./📣️contributions/🟦️.ts";
/** 🔖️Owns the app-engine channel pin and admits contributions from present source owners. */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { declaredComponentKind, type DiscoveredPackage, discoverCatalogPackages, loadCatalogTaxonomy, registryCatalogInputView, type RegistryCatalogInputView } from "@semio-tech/repo-lib/inventory";
import { parseComponentPackageId } from "@semio-tech/plugin-registry/discovery";
import { DESCRIPTOR_JSON_FILENAME, DESCRIPTOR_PACK_FILENAME } from "@semio-tech/framework-plugin/describe/component-build";
import { runtimeParseTomlV1 } from "../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";

const OS = "🧰️framework/🛍️products/💻️os";
const MOD = `${OS}/🔨️modules`;

export type ChannelVersionDescribeOwnerV1 = Readonly<{ ownerRel: string; manifest: string }>;

/** 🏭️Classifies an exact descriptor output against its supplied source-owner declarations. */
export function channelVersionIsDescribeOutputV1(path: string, owners: readonly ChannelVersionDescribeOwnerV1[]): boolean {
  const matching = owners.filter(owner => path === `${owner.ownerRel}/${DESCRIPTOR_JSON_FILENAME}` || path === `${owner.ownerRel}/${DESCRIPTOR_PACK_FILENAME}`);
  if (matching.length > 1) throw Error("Describe output has ambiguous source ownership");
  const owner = matching[0];
  if (!owner || declaredComponentKind(owner.manifest) === undefined) return false;
  parseComponentPackageId(owner.manifest, `${owner.ownerRel}/Cargo.toml`);
  return true;
}

/** 📄️ The source files a version literal is written in: Rust, TypeScript and JSON. */
export const CHANNEL_VERSION_CENSUS_EXTENSIONS: readonly string[] = ["rs", "ts", "tsx", "mts", "json", "jsonc"];

/** 📇️Discovers only contribution declarations owned by physically present package manifests. */
function contributedChannelConsumersV1(packages: readonly DiscoveredPackage[], view: RegistryCatalogInputView): readonly ChannelVersionConsumerV1[] {
  const owners: ChannelVersionContributionOwnerV1[] = [];
  for (const pkg of packages) {
    if (pkg.lang !== "🟦️typescript" && pkg.lang !== "🦀️rust") continue;
    const manifest = view.readText(pkg.manifestPath);
    const document = (pkg.lang === "🦀️rust" ? runtimeParseTomlV1(manifest) : JSON.parse(manifest)) as { package?: { metadata?: { semio?: Record<string, unknown> } }; semio?: Record<string, unknown> };
    const declaration = pkg.lang === "🦀️rust" ? document.package?.metadata?.semio?.["channel-version-consumers"] : document.semio?.channelVersionConsumers;
    if (declaration === undefined) continue;
    const path = `${pkg.ownerRel}/${admitChannelVersionContributionPathV1(declaration)}`;
    const parts = path.split("/");
    for (let index = 1; index < parts.length; index++) if (view.kind(parts.slice(0, index).join("/")) !== "directory") throw Error(`Channel contribution has a missing or symbolic-link ancestor: ${path}`);
    if (view.kind(path) !== "file") throw Error(`Declared channel contribution is not a regular file: ${path}`);
    owners.push({ ownerRoot: pkg.ownerRel, document: JSON.parse(view.readText(path)) });
  }
  return admitChannelVersionContributionsV1(owners);
}

/** 🗂️Reads current source candidates while excluding exact owner-declared producer outputs. */
function channelVersionCandidateFiles(repoRoot: string, consumers: readonly ChannelVersionConsumerV1[], packages: readonly DiscoveredPackage[], view: RegistryCatalogInputView): readonly string[] {
  const roots = channelVersionCensusRoots(packages, consumers);
  const pathspecs = roots.flatMap(root => CHANNEL_VERSION_CENSUS_EXTENSIONS.map(extension => `:(glob)${root}/**/*.${extension}`));
  const listed = runToolSyncV1("git", ["ls-files", "-c", "-o", "-z", "--exclude-standard", "--", ...pathspecs], { cwd: repoRoot, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  if (listed.status !== 0) throw Error(`channel-version census: git ls-files failed (${listed.signal ?? listed.error?.message ?? listed.status}): ${listed.stderr}`);
  const owners = packages.filter(pkg => pkg.lang === "🦀️rust").map(pkg => ({ ownerRel: pkg.ownerRel, manifest: view.readText(pkg.manifestPath) }));
  const probe = /appChannelVersion|channelVersion|CHANNEL_VERSION|app_channel_version|executionProtocol|6170704368616e6e656c56657273696f6e/u;
  return [...new Set(listed.stdout.split("\0"))].filter(path =>
    path.length > 0 && path !== CHANNEL_VERSION_PIN_PATH &&
    !path.startsWith(`${MOD}/🧑‍💻dev/🔖️channel-version/`) && !path.startsWith(`${MOD}/🧑‍💻dev/🧪️tests/🔖️channel-version/`) &&
    view.kind(path) === "file" && probe.test(view.readText(path)) && !channelVersionIsDescribeOutputV1(path, owners)
  );
}

/** 📖️Constructs one source snapshot for a channel check or write operation. */
export function loadChannelVersionSourceV1(repoRoot: string): ChannelVersionSourceViewV1 {
  const view = registryCatalogInputView(repoRoot, loadCatalogTaxonomy());
  const packages = discoverCatalogPackages(repoRoot, loadCatalogTaxonomy(), view);
  const consumers = contributedChannelConsumersV1(packages, view);
  let candidates: readonly string[] | undefined;
  return {
    pin: pinnedChannelVersion(repoRoot),
    consumers,
    get candidates() { return candidates ??= channelVersionCandidateFiles(repoRoot, consumers, packages, view); },
    readText: path => view.readText(path),
  };
}

/** 📌️ The version the pin owns. */
export function pinnedChannelVersion(repoRoot: string): number {
  const pin = JSON.parse(readFileSync(join(repoRoot, CHANNEL_VERSION_PIN_PATH), "utf8")) as { channelVersion?: unknown };
  if (!Number.isInteger(pin.channelVersion) || (pin.channelVersion as number) < 1) throw new Error(`${CHANNEL_VERSION_PIN_PATH} carries no positive integer channelVersion`);
  return pin.channelVersion as number;
}

/** 🧿️ Reads published descriptors from discovered component owners in the supplied source view. */
export function channelVersionDescriptorSourcesV1(packages: readonly Pick<DiscoveredPackage, "ownerRel" | "lang" | "manifestPath">[], view: Pick<RegistryCatalogInputView, "kind" | "readText">): readonly Readonly<{ path: string; text: string }>[] {
  const rows = new Map<string, string>();
  for (const owner of packages) {
    if (owner.lang !== "🦀️rust" || !owner.ownerRel.endsWith("/🧩️component")) continue;
    const path = `${owner.ownerRel}/${DESCRIPTOR_JSON_FILENAME}`;
    if (!channelVersionIsDescribeOutputV1(path, [{ ownerRel: owner.ownerRel, manifest: view.readText(owner.manifestPath) }])) continue;
    const kind = view.kind(path);
    if (kind === null) continue;
    if (kind !== "file") throw Error(`Component descriptor must be a regular file, found ${kind}: ${path}`);
    rows.set(path, view.readText(path));
  }
  return [...rows.keys()].sort().map(path => ({ path, text: rows.get(path)! }));
}

/** 🧾️ The published describe outputs whose execution protocol names another app channel than the pin. */
export function staleChannelDescribeOutputsV1(rows: readonly Readonly<{ path: string; text: string }>[], pin: number): readonly string[] {
  return rows.filter(row => {
    const channel = (JSON.parse(row.text) as { executionProtocol?: { appChannelVersion?: unknown } }).executionProtocol?.appChannelVersion;
    return channel !== pin;
  }).map(row => row.path);
}
