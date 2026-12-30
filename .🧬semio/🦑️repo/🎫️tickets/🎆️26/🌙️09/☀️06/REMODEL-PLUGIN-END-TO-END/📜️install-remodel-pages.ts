/** 📤️ Installs the verified Remodel distribution using the shared Pages transaction. */
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { assertStaticSiteInstallationPathsV1, installPreparedStaticSiteV1, prepareStaticSiteInstallationV1, recoverStaticSite, withStaticSitePublicationLockV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";
import designSources from "./🧫️remodel-pages-design-sources.json" with { type: "json" };
import previousBuild from "./🧫️remodel-pages-previous-build.json" with { type: "json" };

type File = Readonly<{ path: string; bytes: number; sha256: string }>;
const [source, target, audit, mode] = process.argv.slice(2);
if (!source || !target || !audit || (mode !== undefined && mode !== "--dry-run") || process.argv.length > 6) {
  throw Error("usage: install-remodel-pages.ts <verified site> <Pages checkout> <asset audit> [--dry-run]");
}

const root = resolve(source), checkout = resolve(target), host = "remodel.semio-tech.com";
const generated = resolve(import.meta.dir, "🗑️generated");
const sourcePath = relative(generated, root);
if (!sourcePath || sourcePath === ".." || sourcePath.startsWith(".." + sep) || resolve(generated, sourcePath) !== root || basename(checkout) !== host || checkout.startsWith(root + sep)) {
  throw Error("use a ticket build and the Remodel Pages checkout");
}
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const auditBytes = await readFile(audit);
const inspected: { root: string; coreSha256: string; findings: unknown[]; files: number; inventory: File[] } = JSON.parse(auditBytes.toString("utf8"));
if (mode !== "--dry-run") {
  const verifiedBytes = await fileAt(join(dirname(audit), "release-passed.json"));
  if (!verifiedBytes) throw Error("the site has no completed browser verification");
  const verified: { auditSha256: string; coreSha256: string } = JSON.parse(verifiedBytes.toString("utf8"));
  if (verified.auditSha256 !== hash(auditBytes) || verified.coreSha256 !== inspected.coreSha256) {
    throw Error("the site has no matching completed browser verification");
  }
}
const paths = ["assets/", "renderer-modules/", "🔌️plugin-modules/", "🖼️assets/"];
const ownedRootFiles = new Set([".nojekyll", "index.html", "404.html", "🌐️.html", "favicon.ico", "favicon.svg", "🔖️favicon.ico", "🛡️favicon.svg", "🧾️packed.json"]);
const generatedPath = (path: string) => ownedRootFiles.has(path) || paths.some(prefix => path.startsWith(prefix));
const files = inspected.inventory.filter(row => row.path !== "CNAME");
const selected = new Set(files.map(row => row.path));
const controller = new AbortController();
const { signal } = controller;
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
if (inspected.root !== root || inspected.findings.length !== 0 || inspected.files !== inspected.inventory.length || files.length !== selected.size ||
    !["index.html", "404.html", ".nojekyll", "🧾️packed.json"].every(path => selected.has(path)) ||
    files.some(row => !generatedPath(row.path) || row.path in designSources)) {
  throw Error("the asset audit does not authorize this complete Remodel distribution");
}

async function checkoutGit(...args: string[]) {
  const cmd = ["repo", "tools", "exec", "--light", "git", "--", "--no-optional-locks", "-C", checkout, ...args];
  const result = Bun.spawn(cmd, { stdout: "pipe", stderr: "ignore" });
  const [code, output] = await Promise.all([result.exited, new Response(result.stdout).text()]);
  if (code !== 0) throw Error("failed to inspect the Pages checkout with Git");
  return output;
}
async function fileAt(path: string) {
  const facts = await lstat(path).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (facts && !facts.isFile()) throw Error("expected a regular Pages file: " + basename(path));
  return facts ? await readFile(path) : undefined;
}

async function install(destination: string) {
  if (destination !== checkout || (await readFile(join(checkout, "CNAME"), "utf8")).trim() !== host ||
      (await readFile(join(root, "CNAME"), "utf8")).trim() !== host) throw Error("the target host differs from Remodel Pages");
  const baseline = new Map<string, string>();
  for (const entry of (await checkoutGit("ls-tree", "-r", "-z", previousBuild.tree)).split("\0").filter(Boolean)) {
    const boundary = entry.indexOf("\t");
    const [mode, kind, object] = entry.slice(0, boundary).split(" ");
    const path = entry.slice(boundary + 1);
    if ((mode === "100644" || mode === "100755") && kind === "blob" && object && generatedPath(path)) baseline.set(path, object);
  }
  if (!baseline.has("index.html")) throw Error("the known deployment entry is missing");
  const owned = (path: string, bytes: Uint8Array) =>
    baseline.get(path) === createHash("sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex");
  const obsolete: string[] = [];
  for (const path of previousBuild.obsolete) {
    if (selected.has(path) || !baseline.has(path)) continue;
    const current = await fileAt(join(checkout, path));
    if (current && owned(path, current)) obsolete.push(path);
  }
  for (const [path, expected] of Object.entries(designSources)) {
    const current = await fileAt(join(checkout, path));
    if (current && (!owned(path, current) || hash(current) !== expected)) throw Error("unverified old design source: " + path);
  }
  assertStaticSiteInstallationPathsV1(checkout, [...selected, ...obsolete]);
  const changes: File[] = [], replace: string[] = [];
  for (const row of files) {
    signal.throwIfAborted();
    const next = await fileAt(join(root, row.path));
    if (!next || next.length !== row.bytes || hash(next) !== row.sha256) throw Error("candidate changed after audit: " + row.path);
    const previous = await fileAt(join(checkout, row.path));
    if (previous && previous.length === row.bytes && hash(previous) === row.sha256) continue;
    if (previous && !owned(row.path, previous)) throw Error("file differs from the previous publication: " + row.path);
    if (previous) replace.push(row.path);
    changes.push(row);
  }
  changes.sort((a, b) => Number(a.path === "index.html") - Number(b.path === "index.html") || a.path.localeCompare(b.path));
  const plan = { remove: [...replace, ...obsolete], add: changes.map(row => row.path) };
  console.log(JSON.stringify({ add: changes.length - replace.length, replace: replace.length, remove: obsolete.length, unchanged: files.length - changes.length, dryRun: mode === "--dry-run" }));
  if (mode === "--dry-run" || (!plan.add.length && !plan.remove.length)) return;
  const { staged } = await prepareStaticSiteInstallationV1(checkout);
  try {
    for (const row of changes) {
      const current = await readFile(join(root, row.path), { signal });
      if (current.length !== row.bytes || hash(current) !== row.sha256) throw Error("candidate changed while staging: " + row.path);
      const destinationPath = join(staged, row.path);
      await mkdir(dirname(destinationPath), { recursive: true });
      await writeFile(destinationPath, current, { flag: "wx", signal });
    }
    for (const path of plan.remove) {
      const current = await fileAt(join(checkout, path));
      if (!current || !owned(path, current)) throw Error("the previous publication changed during staging: " + path);
    }
    const replacing = new Set(replace);
    for (const path of plan.add) {
      if (!replacing.has(path) && await fileAt(join(checkout, path))) throw Error("a new file appeared during staging: " + path);
    }
    await installPreparedStaticSiteV1(checkout, plan, {
      signal,
      progress: (done, total) => { if (done === total || done % 64 === 0) console.log(`Installed ${done} of ${total} Pages files`); },
    });
  } catch (error) {
    await recoverStaticSite(checkout);
    throw error;
  }
}

try {
  if (mode === "--dry-run") await install(checkout);
  else await withStaticSitePublicationLockV1(checkout, async destination => {
    signal.throwIfAborted();
    await install(destination);
  });
} finally {
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
