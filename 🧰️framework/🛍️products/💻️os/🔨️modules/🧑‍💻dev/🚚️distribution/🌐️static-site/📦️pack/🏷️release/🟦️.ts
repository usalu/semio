import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import type { StaticSiteManifest } from "../../🛰️routes/🟦️.ts";

export type StaticSiteReleasePaths = Readonly<{ stableRoots: readonly string[]; releaseRoots?: readonly string[] }>;

const ROOT_FILES = [".nojekyll", "CNAME", "index.html", "404.html", "favicon.ico", "favicon.svg", "🔖️favicon.ico", "🛡️favicon.svg", "semio-site.json", "semio-update-worker.js", "🧾️packed.json", "LICENSE.md", "NOTICE.txt"];
const RELEASE_SLOT = "__SEMIO_STATIC_RELEASE_ID__";
const RELEASE_PREFIX = "/r/" + RELEASE_SLOT;
const absoluteAsset = /(["'\x60(=])\/((?:[^\s/"'\x60?#[\](){},;=<>]+\/)*[^\s/"'\x60?#[\](){},;=<>]+)(?=\/|["'\x60)?#])/gu;
const relativePageAsset = /(\b(?:src|href)=(["']))(?:\.\/)?((?:[^\s/"'?#[\](){},;=<>]+\/)*[^\s/"'?#[\](){},;=<>]+)(?=\/|["'? #])/gu;
const relativeViteAsset = /(["'\x60])(assets\/[A-Za-z0-9_-]+\.[a-z0-9]+)(?=["'\x60])/gu;

const decoded = (root: string): string => {
  try { return decodeURIComponent(root); } catch { return root; }
};

/** 🏡️ Lists root paths that stay outside a release directory. */
export function staticSiteStableRootsV1(policy: StaticSiteReleasePaths): ReadonlySet<string> {
  return new Set([...ROOT_FILES, ...policy.stableRoots]);
}

/** 🏷️ Checks whether a path is placed inside its immutable release directory. */
export function staticSitePathIsReleasedV1(path: string, policy: StaticSiteReleasePaths): boolean {
  return (policy.releaseRoots ?? []).some(root => path === root || path.startsWith(root + "/"));
}

/** 🧭️ Gives packed assets immutable URLs while preserving stable roots and their nested release exceptions. */
export async function versionPackedStaticSiteV1(out: string, paths: readonly string[], policy: StaticSiteReleasePaths, signal?: AbortSignal): Promise<StaticSiteManifest> {
  if (policy.stableRoots.includes("r") || paths.some(path => path === "r" || path.startsWith("r/"))) throw new Error("The release directory is reserved");
  const releaseRoots = policy.releaseRoots ?? [];
  const manifestPath = join(out, "semio-site.json");
  const unscoped: StaticSiteManifest = JSON.parse(await readFile(manifestPath, "utf8"));
  const logicalPaths = unscoped.files.map(file => decoded(file.path.replace(/^\/+/u, "")));
  if (new Set(releaseRoots).size !== releaseRoots.length || releaseRoots.some(root => root.split("/").length < 2 || root.split("/").some(part => !part || part === "." || part === ".." || /[\\:\x00-\x1f]/u.test(part)) || !policy.stableRoots.some(stable => root.startsWith(stable + "/")) || !(paths.some(path => path.startsWith(root + "/")) || logicalPaths.some(path => path.startsWith(root + "/"))))) {
    throw new Error("Release roots must be present nested paths inside stable roots");
  }
  if (releaseRoots.some((root, index) => releaseRoots.some((other, otherIndex) => otherIndex !== index && (root.startsWith(other + "/") || other.startsWith(root + "/"))))) throw new Error("Release roots cannot overlap");
  const kept = staticSiteStableRootsV1(policy);
  const roots = new Set(paths.map(path => path.split("/")[0]!).filter(root => !kept.has(root)));
  const referenced = new Set(roots);
  for (const path of logicalPaths) {
    const root = path.split("/")[0]!;
    if (!kept.has(root)) referenced.add(root);
  }
  const movedPaths = [...roots, ...releaseRoots.filter(root => paths.some(path => path.startsWith(root + "/")))];
  const identity = createHash("sha256"), changed: string[] = [], published = new Set(paths);
  const scoped = (path: string): boolean => referenced.has(path.split("/")[0]!) || staticSitePathIsReleasedV1(path, policy);
  for (const path of paths) {
    signal?.throwIfAborted();
    const location = join(out, path);
    const hash = createHash("sha256");
    if ((scoped(path) || path === "index.html" || path === "semio-site.json") && /\.(?:m?js|css|html|json)$/u.test(path)) {
      const body = await readFile(location, "utf8");
      if (body.includes(RELEASE_SLOT)) throw new Error("The build uses the reserved static release marker");
      let updated = body.replace(absoluteAsset, (match, delimiter: string, asset: string) => scoped(decoded(asset)) ? delimiter + RELEASE_PREFIX + "/" + asset : match);
      if (path === "index.html") updated = updated.replace(relativePageAsset, (match, delimiter: string, _quote: string, asset: string) => scoped(decoded(asset)) ? delimiter + RELEASE_PREFIX + "/" + asset : match);
      if (/\.m?js$/u.test(path)) updated = updated.replace(relativeViteAsset, (match, delimiter: string, asset: string) => published.has(asset) && scoped(asset) ? delimiter + RELEASE_PREFIX.slice(1) + "/" + asset : match);
      if (updated !== body) {
        await writeFile(location, updated);
        changed.push(path);
      }
      hash.update(updated);
    } else for await (const chunk of createReadStream(location, { signal })) hash.update(chunk);
    identity.update(path + "\0").update(hash.digest());
  }
  const release = identity.digest("hex").slice(0, 12), prefix = "/r/" + release;
  const directory = join(out, prefix);
  await mkdir(directory, { recursive: true });
  for (const path of movedPaths) {
    signal?.throwIfAborted();
    const destination = join(directory, path);
    await mkdir(dirname(destination), { recursive: true });
    await rename(join(out, path), destination);
  }
  for (const path of changed) {
    signal?.throwIfAborted();
    const location = join(scoped(path) ? directory : out, path), body = await readFile(location, "utf8");
    await writeFile(location, body.replaceAll(RELEASE_SLOT, release));
  }
  const manifest: StaticSiteManifest = { ...JSON.parse(await readFile(manifestPath, "utf8")), release };
  await writeFile(manifestPath, JSON.stringify(manifest) + "\n");
  return manifest;
}
