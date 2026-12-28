/** 🔬️ Counts Rust source lines. It is its own module so that asking for a line count loads no part of the admission broker, neither at run time nor in a type check.
 * @see ../🟦️.ts */
import { readdir, readFile, stat } from "node:fs/promises";
import { dirname, join, parse, relative, resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import schema from "../../../../../📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json" with { type: "json" };

const policy = schema.definitions.Policy.const;

/** 🧾️ The lines of one source file: its line feeds. */
export const sourceLinesV1 = (bytes: Uint8Array): number => {
  let lines = 0;
  for (const byte of bytes) if (byte === 10) lines++;
  return lines;
};

/** 📚️ The lines of the modules a library or binary root pulls in through `mod` declarations and `#[path]` mounts (disabled cfg branches excluded), `undefined` when the closure cannot be resolved without the compiler: the unit's own sources, never those of the packages that share its taxonomy folder.
 * @see ../../../../../📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts */
export async function moduleClosureLinesV1(source: string, seen?: (path: string) => void): Promise<number | undefined> {
  const entry = resolve(source), root = parse(entry).root, lengths = new Map<string, number>();
  try {
    const inputs = await readRustSourceClosureV1([entry], root, [], async path => {
      seen?.(path);
      const bytes = await readFile(path).catch(() => null);
      if (bytes) lengths.set(relative(root, path).replaceAll("\\", "/"), sourceLinesV1(bytes));
      return bytes;
    }, undefined, undefined, false);
    return inputs.filter(input => input.kind === "source").reduce((total, input) => total + lengths.get(input.path)!, 0);
  } catch { return undefined; }
}

/** 📦️ Whether a directory is a package of its own: it holds a manifest, or its package folder holds one for a language. */
async function packageDirectory(directory: string, entries: readonly Readonly<{ name: string; isFile(): boolean }>[]): Promise<boolean> {
  const { packageManifestFile: manifest, packageFolder: folder } = policy;
  if (entries.some((entry) => entry.isFile() && entry.name === manifest)) return true;
  if (!entries.some((entry) => entry.name === folder)) return false;
  const languages = await readdir(join(directory, folder)).catch(() => []);
  return (await Promise.all(languages.map((language) => stat(join(directory, folder, language, manifest)).then((found) => found.isFile(), () => false)))).includes(true);
}

/** 🗂️ The Rust lines below a directory, without the nested packages and skipped directories. */
export async function directoryLinesV1(root: string, seen?: (path: string) => void): Promise<number> {
  const walk = async (directory: string, nested: boolean): Promise<number> => {
    let lines = 0;
    seen?.(directory);
    const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
    if (nested && await packageDirectory(directory, entries)) return 0;
    for (const entry of entries) {
      if (entry.isDirectory() && !policy.sourceSkipDirectories.includes(entry.name)) lines += await walk(join(directory, entry.name), true);
      else if (entry.isFile() && entry.name.endsWith(policy.sourceExtension)) {
        seen?.(join(directory, entry.name));
        lines += sourceLinesV1(await readFile(join(directory, entry.name)));
      }
    }
    return lines;
  };
  return walk(root, false);
}

/** 🔬️ Thousands of Rust source lines of a root source, measured afresh, telling every file and directory the count rests on.
 * @see ../🟦️.ts */
export async function measureSourceKlocV1(source: string, seen: (path: string) => void): Promise<number> {
  const entry = resolve(source);
  seen(entry);
  return (await moduleClosureLinesV1(entry, seen) ?? await directoryLinesV1(dirname(entry), seen)) / 1000;
}
