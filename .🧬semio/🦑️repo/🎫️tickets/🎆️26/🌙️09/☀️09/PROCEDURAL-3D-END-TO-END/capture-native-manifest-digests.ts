/** 🧾️ Witnesses unchanged Cargo input bytes before a separate live edit. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { openSealedCompilerSource, type NativeCompilerSeal } from "./native-compiler-source";

type Witness = { path: string; sha256: string; mtimeMs: number; capturedAtMs: number; archivedSeal?: string; captureLogSha256?: string };
const generated = join(import.meta.dir, "🗑️generated");
const index = join(generated, "native-manifest-digests.json");
const witnesses: Witness[] = existsSync(index) ? JSON.parse(readFileSync(index,"utf8")) : [];
const args = process.argv.slice(2);
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const original = args.includes("--sealed-original") ? archivedSource() : undefined;
for (const argument of args.filter(value => value !== "--sealed-original")) {
  const file = resolve(argument);
  const path = relative(process.cwd(), file).split(sep).join("/");
  if (path === ".." || path.startsWith("../") || isAbsolute(path) || !/Cargo\.(?:toml|lock)$/u.test(path)) throw Error(`Invalid Cargo source path: ${argument}`);
  const row = original ? original.witness(path) : liveWitness(file, path);
  witnesses.push(row);
  console.log(JSON.stringify(row));
}
const next = index + ".new";
writeFileSync(next, JSON.stringify(witnesses));
renameSync(next, index);

function liveWitness(file: string, path: string): Witness {
  const before = statSync(file);
  const sha256 = sha(readFileSync(file));
  const after = statSync(file);
  if (before.ino !== after.ino || before.mtimeMs !== after.mtimeMs || before.size !== after.size) throw Error(`Cargo source changed while recording it: ${path}`);
  return { path, sha256, mtimeMs: after.mtimeMs, capturedAtMs: Date.now() };
}

function archivedSource() {
  const sealPath = join(generated, "compiler-input-seal.original.json");
  const seal: NativeCompilerSeal = JSON.parse(readFileSync(sealPath, "utf8"));
  const contents = readFileSync(join(generated, "compiler-input-sha256.original.json"));
  const logPath = join(generated, "compiler-input-capture.log");
  const log = readFileSync(logPath);
  const capturedAtMs = statSync(logPath).mtimeMs;
  const archived = new Map<string, string>(Object.entries(JSON.parse(contents.toString("utf8"))));
  if (seal.version !== 1 || seal.readOnly !== true || sha(contents) !== seal.manifestSha256 || archived.size !== seal.files
      || !log.toString("utf8").endsWith(`captured ${seal.files} verified source identities\n`)) {
    throw Error("The original compiler source archive lacks its verified capture evidence");
  }
  const current = openSealedCompilerSource(seal.sourceRoot);
  const captureLogSha256 = sha(log);
  return { witness(path: string): Witness {
    const { sha256 } = current.read(path);
    const { mtimeMs } = statSync(join(current.root, path));
    if (sha256 !== archived.get(path) || mtimeMs > capturedAtMs) throw Error(`Original sealed manifest has changed: ${path}`);
    return { path, sha256, mtimeMs, capturedAtMs, archivedSeal: seal.manifestSha256, captureLogSha256 };
  } };
}
