/** 🧾️ Plans digest-bound adoption of collisions proven to belong to Remodel's pinned previous Pages tree. */
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import { join } from "node:path";
import { readSitePromotionCandidateV1, SITE_MANIFEST, type SiteAdoptionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import previous from "./🧫️remodel-pages-previous-build.json" with { type: "json" };

type Entry = Readonly<{ path: string; bytes: number; sha256: string }>;
const protectedRoots = new Set(["cname", "readme.md", ".git"]);

function safePath(path: string): void {
  if (!path || /[\\:\u0000-\u001f]/u.test(path) || path.split("/").some(part => !part || part === "." || part === "..")) throw Error(`Invalid site path: ${path}`);
}

async function regular(root: string, path: string): Promise<string | undefined> {
  safePath(path);
  let at = root;
  const parts = path.split("/");
  for (const [index, part] of parts.entries()) {
    at = join(at, part);
    const stat = await lstat(at).catch((error: NodeJS.ErrnoException) => { if (error.code === "ENOENT") return undefined; throw error; });
    if (!stat) return undefined;
    if (stat.isSymbolicLink() || (index === parts.length - 1 ? !stat.isFile() : !stat.isDirectory())) throw Error(`Not a regular site file: ${path}`);
  }
  return at;
}

async function fingerprints(path: string): Promise<{ bytes: number; sha256: string; git: string }> {
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    const before = await file.stat();
    if (!before.isFile()) throw Error("Site file is not regular");
    const sha256 = createHash("sha256"), git = createHash("sha1").update(`blob ${before.size}\0`);
    let bytes = 0;
    for await (const chunk of file.createReadStream({ autoClose: false })) { sha256.update(chunk); git.update(chunk); bytes += chunk.length; }
    const after = await file.stat();
    if (bytes !== before.size || before.size !== after.size || before.mtimeMs !== after.mtimeMs || before.ino !== after.ino || before.dev !== after.dev) throw Error("Site file changed while being read");
    return { bytes, sha256: sha256.digest("hex"), git: git.digest("hex") };
  } finally { await file.close(); }
}

/** 🌳️ Reads the exact pinned tree through the repository's managed Git interface. */
async function pinnedTree(destination: string): Promise<Map<string, string>> {
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "git", "--", "--no-optional-locks", "-C", destination, "ls-tree", "-r", "-z", previous.tree], { stdout: "pipe", stderr: "pipe" });
  const [code, output, error] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  if (code !== 0) throw Error(`Cannot inspect pinned Pages tree: ${error.slice(0, 500)}`);
  const tree = new Map<string, string>();
  for (const row of output.split("\0")) {
    if (!row) continue;
    const match = /^(100644|100755) blob ([0-9a-f]{40})\t([^\0]+)$/u.exec(row);
    if (!match) continue;
    safePath(match[3]!);
    if (tree.has(match[3]!)) throw Error(`Duplicate pinned tree path: ${match[3]}`);
    tree.set(match[3]!, match[2]!);
  }
  if (!tree.has("index.html")) throw Error("Pinned Pages tree has no index.html");
  return tree;
}

/** 🧪️ Plans against already obtained tree evidence; the public entry obtains that evidence from the fixed Git tree. */
export async function planAdoptionsAgainstTreeV1(destination: string, files: readonly Entry[], tree: ReadonlyMap<string, string>): Promise<readonly SiteAdoptionV1[]> {
  const root = await realpath(destination);
  if (await regular(root, SITE_MANIFEST)) return [];
  const grants: SiteAdoptionV1[] = [], seen = new Set<string>();
  for (const file of files) {
    safePath(file.path);
    const folded = file.path.toLowerCase();
    if (seen.has(folded)) throw Error(`Duplicate candidate path: ${file.path}`);
    seen.add(folded);
    if (protectedRoots.has(folded.split("/")[0]!)) continue;
    const path = await regular(root, file.path);
    if (!path) continue;
    const actual = await fingerprints(path);
    if (actual.bytes === file.bytes && actual.sha256 === file.sha256) continue;
    if (folded === SITE_MANIFEST || folded === "r" || folded.startsWith("r/")) throw Error(`Immutable path cannot be adopted: ${file.path}`);
    if (tree.get(file.path) !== actual.git) throw Error(`Collision differs from the pinned Pages tree: ${file.path}`);
    grants.push({ path: file.path, sha256: actual.sha256 });
  }
  return grants.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
}

/** 🧾️ Plans only the changed, unowned collisions from a digest-verified authored candidate. */
export async function planRemodelAdoptionsV1(request: Readonly<{ candidate: string; receiptSha256: string; destination: string }>): Promise<readonly SiteAdoptionV1[]> {
  const candidate = await readSitePromotionCandidateV1(request.candidate, request.receiptSha256);
  const destination = await realpath(request.destination);
  if (await regular(destination, SITE_MANIFEST)) return [];
  return planAdoptionsAgainstTreeV1(destination, candidate.files, await pinnedTree(destination));
}
