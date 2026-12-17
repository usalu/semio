import { createHash } from "node:crypto";
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import patch from "./🔣️.json" with { type: "json" };
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

/** 🩹️ Applies the reduced-memory replacements to the walrus source file; each `before` must occur exactly once ([walrus](https://github.com/wasm-bindgen/walrus)). */
export function reducedMemoryWalrusSourceV1(source: string): string {
  return patch.walrus.replacements.reduce((text, row) => {
    if (text.split(row.before).length !== 2) throw refuseCachingV1("invalid", "wasm-bindgen.reduced-memory-source-drift", { file: patch.walrus.file });
    return text.replace(row.before, () => row.after);
  }, source);
}

/** 🔒️ Turns a published lockfile into one that resolves walrus from a path: the registry `source` and `checksum` of that package go, every other pin stays. */
export function reducedMemoryLockV1(lock: string): string {
  const blocks = lock.split(/\n(?=\[\[package\]\])/u);
  return blocks.map(block => /^\[\[package\]\]\nname = "walrus"\n/u.test(block) ? block.split("\n").filter(line => !/^(source|checksum) = /u.test(line)).join("\n") : block).join("\n");
}

/** 📄️ Appends the path patch of walrus and an empty workspace table (the staged generator builds on its own, never inside the repository workspace) to the manifest of the generator. */
export function reducedMemoryManifestV1(manifest: string, walrusDirectory: string): string {
  return manifest.replace(/\s*$/u, "\n") + `\n[workspace]\n\n[patch.crates-io]\nwalrus = { path = ${JSON.stringify(walrusDirectory.replaceAll("\\", "/"))} }\n`;
}

/** 🏷️ The content of the stamp beside the installed generator: it names the generator version and the digest of the patch, so a changed patch rebuilds. */
export function reducedMemoryStampV1(version: string): string {
  return `${patch.stamp} wasm-bindgen ${version} walrus ${patch.walrus.version} ${createHash("sha256").update(JSON.stringify(patch.walrus)).digest("hex").slice(0, 16)}\n`;
}

/** 📍️ The stamp file of an installed generator. */
export function reducedMemoryStampPathV1(command: string): string {
  return `${command}.${patch.stamp}`;
}

/** ✅️ Whether the installed generator carries the stamp of the current patch. */
export function reducedMemoryReadyV1(command: string, version: string, port: Readonly<{ read(path: string): string | undefined }> = { read: path => existsSync(path) ? readFileSync(path, "utf8") : undefined }): boolean {
  return port.read(reducedMemoryStampPathV1(command)) === reducedMemoryStampV1(version);
}

const registrySource = (home: string, name: string): string => {
  const base = join(home, "registry", "src");
  const found = existsSync(base) ? readdirSync(base).map(index => join(base, index, name)).find(existsSync) : undefined;
  if (found === undefined) throw refuseCachingV1("invalid", "wasm-bindgen.reduced-memory-source-missing", { name });
  return found;
};

/** 🏗️ Stages the locked generator and the patched walrus sources from the Cargo registry of `home` into `stage` and returns the manifest directory to build with `cargo build --release --locked --offline --bin wasm-bindgen`. */
export function stageReducedMemoryBindgenV1(home: string, version: string, stage: string): string {
  const cli = join(stage, "cli"), walrus = join(stage, "walrus");
  cpSync(registrySource(home, `wasm-bindgen-cli-${version}`), cli, { recursive: true });
  cpSync(registrySource(home, `walrus-${patch.walrus.version}`), walrus, { recursive: true });
  const file = join(walrus, patch.walrus.file);
  writeFileSync(file, reducedMemoryWalrusSourceV1(readFileSync(file, "utf8")));
  writeFileSync(join(cli, "Cargo.toml"), reducedMemoryManifestV1(readFileSync(join(cli, "Cargo.toml"), "utf8"), walrus));
  writeFileSync(join(cli, "Cargo.lock"), reducedMemoryLockV1(readFileSync(join(cli, "Cargo.lock"), "utf8")));
  return cli;
}

/** 📦️ Installs the built generator over the stock one and writes the stamp. */
export function installReducedMemoryBindgenV1(built: string, command: string, version: string): void {
  mkdirSync(join(command, ".."), { recursive: true });
  copyFileSync(built, command);
  writeFileSync(reducedMemoryStampPathV1(command), reducedMemoryStampV1(version));
}
