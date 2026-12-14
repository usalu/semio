/** 📒️ The ledger of a resumable sweep: one JSON line per unit run (verdict `green`, `red`, or `not-run` when the machine failed before the unit could say anything: no space, memory or time), with the sha-256 of the asset file, the digest of the unit's work (its clips and poses), the digest of the library that produced the files, the digest of the checking code, the verdict and the seconds. A later run repeats a unit only when one of the three digests changed; when the asset file is unchanged but the library or the checking code changed, the run says so (a change there could alter verdicts, so no result is reused across it).
 *
 * @see ../🟦️.ts — the case that appends and consults it
 */
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, normalize } from "node:path";

/** 🧾️ One line of the ledger. */
export type LedgerRecord = { readonly unit: string; readonly asset: string; readonly assetSha256: string; readonly work: string; readonly library: string; readonly checker: string; readonly verdict: "green" | "red" | "not-run"; readonly seconds: number; readonly at: string; readonly route?: string; readonly message?: string };

/** 📖️ The last record of every unit in the ledger file (absent file: none). */
export function readLedger(path: string): Map<string, LedgerRecord> {
  const last = new Map<string, LedgerRecord>();
  if (!existsSync(path)) return last;
  for (const line of readFileSync(path, "utf8").split("\n")) if (line.trim() !== "") last.set((JSON.parse(line) as LedgerRecord).unit, JSON.parse(line) as LedgerRecord);
  return last;
}

/** ✍️ Appends one record. */
export const appendLedger = (path: string, record: LedgerRecord): void => appendFileSync(path, `${JSON.stringify(record)}\n`);

/** 🔁️ Whether the earlier green record of a unit still holds for the current digests, or why it does not. */
export function reuse(record: LedgerRecord | undefined, now: { readonly assetSha256: string; readonly work: string; readonly library: string; readonly checker: string }): { readonly reuse: boolean; readonly why: string } {
  if (record === undefined) return { reuse: false, why: "never run" };
  if (record.verdict !== "green") return { reuse: false, why: record.verdict === "red" ? "was red" : "was not run" };
  if (record.assetSha256 !== now.assetSha256) return { reuse: false, why: "asset changed" };
  if (record.work !== now.work) return { reuse: false, why: "the clips and poses of the unit changed" };
  if (record.library !== now.library) return { reuse: false, why: "library changed, verdicts could differ: not reused" };
  if (record.checker !== now.checker) return { reuse: false, why: "checking code changed, verdicts could differ: not reused" };
  return { reuse: true, why: "unchanged" };
}

const sha256 = (data: string | Uint8Array): string => createHash("sha256").update(data).digest("hex");

/** 🕸️ The files a set of entry files imports by relative specifier, transitively (the entries included, sorted): the code a verdict depends on, whatever folder it lies in; bare imports (packages) are covered by their versions, see {@link digestOf}. */
export function closureOf(entries: readonly string[]): string[] {
  const seen = new Set<string>();
  const stack = [...entries];
  const pattern = /(?:from|import)\s*\(?\s*"(\.[^"]+)"/gu;
  while (stack.length > 0) {
    const file = stack.pop()!;
    if (seen.has(file) || !existsSync(file) || !statSync(file).isFile()) continue;
    seen.add(file);
    for (const match of readFileSync(file, "utf8").matchAll(pattern)) {
      const target = normalize(join(dirname(file), match[1]!));
      for (const candidate of [target, `${target}.ts`]) if (existsSync(candidate) && statSync(candidate).isFile()) stack.push(candidate);
    }
  }
  return [...seen].sort();
}

/** 📂️ Every file below a folder (sorted by the caller), none for a folder that does not exist. */
export const filesUnder = (folder: string): string[] => (existsSync(folder) ? readdirSync(folder, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? filesUnder(join(folder, e.name)) : [join(folder, e.name)])) : []);

const versionOf = (require: NodeRequire, name: string): string => {
  try {
    let folder = dirname(require.resolve(name));
    for (let up = 0; up < 8; up++, folder = dirname(folder)) {
      const manifest = join(folder, "package.json");
      if (existsSync(manifest)) {
        const found = JSON.parse(readFileSync(manifest, "utf8")) as { name?: string; version?: string };
        if (found.name === name) return found.version ?? "no version";
      }
    }
    return "version not found";
  } catch {
    return "not resolvable";
  }
};

/** 🔏️ The digest of code files, data folders and package versions, with the sha-256 of every part (so a later run can say which parts changed). `root` names the repository root the paths are recorded relative to; `packages` are resolved from the file `from` and recorded with their version. */
export function digestOf(root: string, from: string, files: readonly string[], folders: readonly string[], packages: readonly string[]): { readonly digest: string; readonly parts: Readonly<Record<string, string>> } {
  const parts: Record<string, string> = {};
  for (const file of [...files, ...folders.flatMap(filesUnder)].sort()) parts[file.startsWith(root) ? file.slice(root.length + 1) : file] = sha256(readFileSync(file));
  const require = createRequire(from);
  for (const name of packages) parts[`package ${name}`] = versionOf(require, name);
  return { digest: sha256(JSON.stringify(parts)), parts };
}

/** 🧳️ Remembers the parts of a digest next to the ledger (one JSON line per digest, once), so that the units of an old digest can be compared with the current code: which files differ. */
export function rememberDigest(ledgerPath: string, digest: string, parts: Readonly<Record<string, string>>): void {
  const path = `${ledgerPath}.digests`;
  if (existsSync(path) && readFileSync(path, "utf8").includes(`"digest":"${digest}"`)) return;
  appendFileSync(path, `${JSON.stringify({ digest, parts })}\n`);
}
