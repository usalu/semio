import {createHash} from "node:crypto";
import {existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {spawnSync} from "node:child_process";

const module = resolve(import.meta.dir, "..");
const source = join(module, "🦀️.rs");
const policy = join(module, "🔣️policy.json");

/** 🧭️ The repository root: the nearest ancestor that holds the Cargo configuration naming the gate. */
export function repositoryRoot(from: string): string {
  for (let directory = from; ; directory = dirname(directory)) {
    if (existsSync(join(directory, ".cargo", "config.toml"))) return directory;
    if (dirname(directory) === directory) throw new Error("no .cargo/config.toml above " + from);
  }
}

/** 🔏️ The digest of the std-only source and of the policy the gate is built from: the identity a stored or tracked gate binary is checked against.
 * @see ../🦀️.rs */
export function sourceDigest(): string {
  return createHash("sha256").update(readFileSync(source)).update(readFileSync(policy)).digest("hex");
}

/** 🔨️ Builds `.cache/rustc-gate/rustc-gate` (`.exe` on Windows) from the std-only source when the stored source digest differs; the compile is one plain `rustc` run (never Cargo, so never gated) written beside the target and renamed into place, so concurrent callers and running compilers are never disturbed.
 * @see ../🦀️.rs */
export function ensureRustcGate(root: string = repositoryRoot(module)): string {
  const directory = join(root, ".cache", "rustc-gate");
  const binary = join(directory, process.platform === "win32" ? "rustc-gate.exe" : "rustc-gate");
  const digestFile = binary + ".source-sha256";
  const digest = sourceDigest();
  if (existsSync(binary) && existsSync(digestFile) && readFileSync(digestFile, "utf8") === digest) return binary;
  mkdirSync(directory, {recursive: true});
  const staged = binary + ".tmp-" + process.pid + (process.platform === "win32" ? ".exe" : "");
  const build = spawnSync("rustc", ["--edition", "2024", "-O", "--crate-name", "rustc_gate", "-C", "debuginfo=0", "-C", "panic=abort", "-o", staged, source], {cwd: root, stdio: ["ignore", "inherit", "inherit"], env: {...process.env, RUSTC_WRAPPER: ""}});
  if (build.status !== 0) throw new Error("the rustc gate does not compile (status " + build.status + ")");
  try {
    renameSync(staged, binary);
    writeFileSync(digestFile, digest);
  } catch (failure) {
    rmSync(staged, {force: true});
    if (!existsSync(binary)) throw failure;
    console.error("rustc-gate: the installed gate is in use; keeping it until the next ensure");
  }
  rmSync(staged.replace(/\.exe$/, ".pdb"), {force: true});
  return binary;
}

if (import.meta.main) console.log(ensureRustcGate(process.argv[2] ? resolve(process.argv[2]) : undefined));
