import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync} from "node:fs";
import {basename, isAbsolute, join, relative, resolve, sep} from "node:path";

const [first, second, planPath, mode, journalProof] = process.argv.slice(2);
if (!first || !second || !planPath || !isAbsolute(first) || !isAbsolute(second) || first === second) {
  throw Error("Two independently retained source roots and a ticket plan are required");
}
const cwd = process.cwd();
const hub = "🌎️hub";
const sha = (bytes: Uint8Array | string): string => createHash("sha256").update(bytes).digest("hex");
const pauseFile = join(cwd, ".cache", "f", "sync.json");
const pauseBytes = existsSync(pauseFile) ? readFileSync(pauseFile) : undefined;
const checkReplica = (): void => {
  if (journalProof !== undefined) {
    if (pauseBytes !== undefined || existsSync(pauseFile)) throw Error("The observed active replica mode changed");
    return;
  }
  if (pauseBytes === undefined) throw Error("A deliberate pause or active-journal evidence is required");
  const actual = readFileSync(pauseFile);
  const contract = JSON.parse(actual.toString());
  if (!actual.equals(pauseBytes) || contract.enabled !== false || contract.intent !== "deliberate") {
    throw Error("The observed deliberate replica pause changed");
  }
};

const retainMode = (mode: number): number => mode & 0o777;
const excludedNames = new Set([".DS_Store", "AGENTS.md", ".3b40d32", "node_modules", ".cache", ".git"]);
type ClaimedFile = { path: string; sha256: string; bytes: number; mode: number };
type RecoveryInventory = { files: Map<string, ClaimedFile>; skipped: string[] };
function inventory(root: string): RecoveryInventory {
  const files = new Map<string, ClaimedFile>(), skipped: string[] = [];
  const pending = [join(root, hub)];
  while (pending.length) {
    const dir = pending.pop()!;
    const owner = lstatSync(dir);
    if (!owner.isDirectory() || owner.isSymbolicLink()) throw Error("A retained directory has lost physical custody: " + dir);
    for (const entry of readdirSync(dir, {withFileTypes: true})) {
      const file = join(dir, entry.name);
      const short = relative(root, file).split(sep).join("/");
      if (excludedNames.has(entry.name) || entry.name.startsWith("rustc-ice-")) {
        skipped.push(short);
        continue;
      }
      if (entry.isDirectory()) {
        pending.push(file);
        continue;
      }
      if (!entry.isFile()) {
        skipped.push(short);
        continue;
      }
      const bytes = readFileSync(file);
      files.set(short, {path: short, sha256: sha(bytes), bytes: bytes.length, mode: retainMode(lstatSync(file).mode)});
    }
  }
  return {files, skipped: skipped.sort()};
}

const anchors = new Map([
  ["🌎️hub/Cargo.toml", "9794470bae72896389542331ee5c032c615eab0d9d0c7e492e31465186e1651c"],
  ["🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📋️project.json", "7eec13f99b5573e1525e796b48ac15ea72231c0e1fd5d4340f54b56e6c395d97"],
  ["🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts", "e4c0201e7d433d81032327292b4188df9dc340abe08339f56eb112918d2011f0"],
]);

checkReplica();
const a = inventory(first), b = inventory(second);
for (const [file, digest] of anchors) {
  if (a.files.get(file)?.sha256 !== digest || b.files.get(file)?.sha256 !== digest) {
    throw Error("Retained and independently observed peer anchors disagree: " + file);
  }
}
if (a.files.size !== b.files.size) {
  throw Error("The retained Hub roots have different file inventories");
}
const ordered = (files: Iterable<ClaimedFile>) => [...files].sort((x, y) => x.path < y.path ? -1 : x.path > y.path ? 1 : 0);
const baseline = ordered(a.files.values());
for (const file of baseline) {
  const accepted = b.files.get(file.path);
  if (!accepted || accepted.sha256 !== file.sha256 || accepted.mode !== file.mode) {
    throw Error("Retained Hub bytes or executable mode disagree: " + file.path);
  }
}
const baselineDigest = sha(JSON.stringify(baseline));
const replacements = new Map<string, string>();
if (journalProof !== undefined) {
  const proof = JSON.parse(readFileSync(journalProof, "utf8"));
  if (baselineDigest !== "a621fd0a2cd09cae8e34b542f296fe22c11bb0f36e0fe8b2d7a68098176e911e" || proof.malformed !== 0 || proof.deletes.length !== 0 || proof.equal + proof.absent + proof.different.length !== baseline.length) {
    throw Error("The visible journal does not attest the complete retained source baseline");
  }
  for (const row of [...proof.different, ...proof.other]) {
    const path = row.path as string, digest = row.current ?? row.sha256, prior = a.files.get(path);
    if (!path.startsWith(hub + "/") || path.split("/").some(part => part === ".." || excludedNames.has(part)) || /^[a-f0-9]{64}$/u.test(digest) !== true || (row.prior !== undefined && prior?.sha256 !== row.prior)) throw Error("Invalid journal recovery row: " + path);
    const blob = join("/Volumes/semio-store/v1/blobs", digest.slice(0, 2), digest);
    if (!lstatSync(blob).isFile()) throw Error("Published blob is not a regular file: " + path);
    const bytes = readFileSync(blob);
    if (sha(bytes) !== digest) throw Error("Published blob failed byte verification: " + path);
    a.files.set(path, {path, sha256: digest, bytes: bytes.length, mode: prior?.mode ?? 0o444});
    replacements.set(path, blob);
  }
}
const files = ordered(a.files.values());
const digest = sha(JSON.stringify(files));
const longPaths = files.filter(file => [...resolve(cwd, file.path)].length > 256).map(file => file.path);
const leafLength = new Set(longPaths);
const alreadyPresent: string[] = [], missing: ClaimedFile[] = [];
for (const file of files) {
  if (leafLength.has(file.path)) continue;
  const live = lstatSync(join(cwd, file.path), {throwIfNoEntry: false});
  if (!live) missing.push(file);
  else {
    if (!live.isFile() || live.isSymbolicLink()) throw Error("A live source path has a foreign owner: " + file.path);
    alreadyPresent.push(file.path);
  }
}
const summary = {
  sourceDigest: digest,
  baselineDigest,
  journalPublished: [...replacements.keys()].sort(),
  files: files.length,
  missing: missing.length,
  missingBytes: missing.reduce((bytes, file) => bytes + file.bytes, 0),
  alreadyPresent,
  skipped: [...new Set([...a.skipped, ...b.skipped])].sort(),
  longPaths,
};

if (mode !== "--apply") {
  writeFileSync(planPath, JSON.stringify({first, second, summary, candidates: missing}, null, 2) + "\n", {flag: "wx"});
  console.log(JSON.stringify({mode: "preview", ...summary}));
  process.exit(0);
}

const plan = JSON.parse(readFileSync(planPath, "utf8"));
if (plan.first !== first || plan.second !== second || plan.summary.sourceDigest !== digest) {
  throw Error("Recovery plan source identity mismatch");
}
const approved = new Set((plan.candidates as ClaimedFile[]).map(file => file.path));
if (missing.some(file => !approved.has(file.path))) throw Error("Additional paths disappeared after the recovery preview");

const seen = new Set<string>();
function ensurePhysicalAncestors(file: string): void {
  let dir = cwd;
  for (const name of file.split("/").slice(0, -1)) {
    dir = join(dir, name);
    if (seen.has(dir)) continue;
    try { mkdirSync(dir); }
    catch (error) { if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error; }
    const owner = lstatSync(dir);
    if (!owner.isDirectory() || owner.isSymbolicLink()) throw Error("A recovery directory has a foreign owner");
    seen.add(dir);
  }
}
let restored = 0, concurrent = 0;
for (const file of missing) {
  if (restored % 64 === 0) checkReplica();
  if (basename(file.path) === "AGENTS.md" || !file.path.startsWith(hub + "/")) {
    throw Error("Recovery path is outside the authorized source tree");
  }
  ensurePhysicalAncestors(file.path);
  const bytes = readFileSync(replacements.get(file.path) ?? join(first, file.path));
  if (sha(bytes) !== file.sha256) throw Error("Retained source changed after it was verified: " + file.path);
  try {
    writeFileSync(join(cwd, file.path), bytes, {flag: "wx", mode: file.mode | 0o200});
    if (sha(readFileSync(join(cwd, file.path))) !== file.sha256) throw Error("Recovery verification failed: " + file.path);
    restored++;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    concurrent++;
  }
}
checkReplica();
console.log(JSON.stringify({mode: "recovery", ...summary, restored, concurrent, replicaMode: journalProof === undefined ? "deliberately-paused" : "active", replicaModePreserved: true}));
