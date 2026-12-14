/** 🔏️ The content digest of what feeds the DWG library: its `.rs` sources (not the cargo tests) and the package, lib, bin, features, dependencies and profile parts of `Cargo.toml` (not the test targets or the dev dependencies). The build script records it beside the wasm; the test helpers compare it instead of file times.
 *
 * @see https://doc.rust-lang.org/cargo/reference/manifest.html
 */
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const EXCLUDED_DIRECTORIES = new Set(["target", "🧪️cargo", "node_modules"]);
const EXCLUDED_SECTIONS = /^\[+(?:dev-dependencies|test|bench|example|target\.[^\]]*dev-dependencies)\b/u;

/** 📜️ The sources of the library: every `.rs` file below the crate except cargo tests, sorted by path. */
export function sourcesOf(crate: string): string[] {
  const found: string[] = [];
  const walk = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.isDirectory()) {
        if (!EXCLUDED_DIRECTORIES.has(entry.name)) walk(join(directory, entry.name));
      } else if (entry.name.endsWith(".rs")) found.push(join(directory, entry.name));
    }
  };
  walk(crate);
  return found.sort((a, b) => (relative(crate, a) < relative(crate, b) ? -1 : 1));
}

/** 🧾️ `Cargo.toml` without the sections that cannot change the library (test targets, benches, examples, dev dependencies). */
export function manifestOf(text: string): string {
  const kept: string[] = [];
  let skipping = false;
  for (const line of text.split("\n")) {
    if (/^\s*\[/u.test(line)) skipping = EXCLUDED_SECTIONS.test(line.trim());
    if (!skipping) kept.push(line);
  }
  return kept.join("\n");
}

/** 🔢️ The sha256 over the relative path and the bytes of every library source and the library part of the manifest. */
export function sourceDigest(crate: string): string {
  const hash = createHash("sha256");
  for (const file of sourcesOf(crate)) hash.update(`${relative(crate, file)}\0`).update(readFileSync(file)).update("\0");
  hash.update("Cargo.toml\0").update(manifestOf(readFileSync(join(crate, "Cargo.toml"), "utf8")));
  return hash.digest("hex");
}

/** 📌️ Where the digest of a built module is recorded: beside the wasm. */
export const digestPath = (wasm: string): string => `${wasm}.source-digest`;

/** 🏷️ The configuration a DWG module was built in. */
export type Configuration = "prototype" | "release";

/** 🥇️ Whether a module recorded in one configuration serves a wish for another: the optimised `release` module serves both, a `prototype` module never serves a release; a module without a record counts by its content digest alone. */
export const serves = (recorded: string | undefined, wanted: Configuration): boolean => recorded === undefined || recorded === "release" || recorded === wanted;
