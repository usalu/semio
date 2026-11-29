/** 🔏️ Verifies immutable compiler inputs against the ticket's sealed source volume. */
import { createHash } from "node:crypto";
import { lstatSync, readFileSync, readlinkSync, realpathSync } from "node:fs";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

export type NativeCompilerSeal = {
  version: 1;
  sourceRoot: string;
  manifestSha256: string;
  files: number;
  readOnly: true;
};

export function openSealedCompilerSource(requestedRoot: string) {
  const root = realpathSync(resolve(requestedRoot));
  const record = basename(root) === "p3d-req" ? "requester-compiler" : "compiler-input";
  const seal: NativeCompilerSeal = JSON.parse(readFileSync(join(generated, `${record}-seal.json`), "utf8"));
  const manifestBytes = readFileSync(join(generated, `${record}-sha256.json`));
  if (seal.version !== 1 || seal.readOnly !== true || root !== seal.sourceRoot || sha(manifestBytes) !== seal.manifestSha256) {
    throw Error("Native compiler source does not match the recorded read-only seal");
  }
  const manifest = new Map<string, string>(Object.entries(JSON.parse(manifestBytes.toString("utf8"))));
  if (manifest.size !== seal.files || !manifest.size) throw Error("Sealed compiler input count differs from its manifest");
  const verifiedPaths = new Set<string>();

  function read(path: string) {
    const parts = path.split("/");
    if (isAbsolute(path) || parts.some(part => !part || part === "." || part === "..")) throw Error(`Invalid sealed compiler input path: ${path}`);
    const file = resolve(root, path);
    const canonical = realpathSync(file);
    const canonicalPath = relative(root, canonical).split(sep).join("/");
    if (canonicalPath === ".." || canonicalPath.startsWith("../") || isAbsolute(canonicalPath)) {
      throw Error(`Sealed compiler input escapes its source root: ${path}`);
    }
    let prefix = root;
    for (const part of parts) {
      prefix = join(prefix, part);
      if (verifiedPaths.has(prefix)) continue;
      const original = relative(root, prefix).split(sep).join("/");
      if (lstatSync(prefix).isSymbolicLink() && sha(readlinkSync(prefix, { encoding: "buffer" })) !== manifest.get(original)) {
        throw Error(`Sealed compiler link differs from its manifest: ${original}`);
      }
      verifiedPaths.add(prefix);
    }
    const bytes = readFileSync(canonical);
    const digest = sha(bytes);
    if (digest !== manifest.get(canonicalPath)) throw Error(`Sealed compiler input differs from its manifest: ${canonicalPath}`);
    return { bytes, sha256: digest };
  }

  return { root, seal, read };
}
