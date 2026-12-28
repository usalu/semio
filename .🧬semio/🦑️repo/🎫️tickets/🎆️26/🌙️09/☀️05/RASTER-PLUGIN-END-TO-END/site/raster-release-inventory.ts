import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { addProgram, type Metadata } from "./release/crates.ts";
import type { Inventory } from "./release/laws.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import config from "./release/release.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const source = resolve(process.argv[2] ?? workspace);
/** 🧱️ The engines were built from the checkout, not from the program's snapshot, so their locks may be read from another tree. */
const engines = resolve(process.argv[3] ?? source);
/** 🔓️ A stale engine lock is resolved in place for a local proof only; the inventory says so and no publication accepts it. */
const unlocked = process.argv[4] === "--unlocked-engines";
const output = fileURLToPath(new URL("../🗑️generated/raster-release-inventory.json", import.meta.url));
const inventory: Inventory = {
  source: { url: sourceOffer.url, licence: sourceOffer.licence },
  crates: [],
  embedded: [],
};

const TOOLCHAIN = "nightly-2026-07-20-aarch64-apple-darwin";
let typst: string | undefined;
for (const program of config.programs) {
  console.log(`Inventory: ${program.label}`);
  const loose = unlocked && program.workspace !== "🌎️hub";
  const home = process.env.RASTER_CARGO_HOME;
  const query = Bun.spawn([
    ...(home ? [join(homedir(), ".rustup/toolchains", TOOLCHAIN, "bin/cargo")] : ["repo", "cargo", "--store=shared", "--configuration=release", "--"]),
    "metadata", ...(home ? ["--offline"] : []), ...(loose ? [] : ["--locked"]), "--format-version", "1",
    "--filter-platform", program.target, "--manifest-path", join(program.workspace === "🌎️hub" ? source : engines, program.workspace, "Cargo.toml"),
  ], { env: home ? { ...process.env, CARGO_HOME: home, RUSTC: join(homedir(), ".rustup/toolchains", TOOLCHAIN, "bin/rustc"), RUSTC_WRAPPER: "", RUSTC_WORKSPACE_WRAPPER: "" } : process.env, cwd: home ? tmpdir() : workspace, stdout: "pipe", stderr: "inherit" });
  const result = await new Response(query.stdout).text();
  const status = await query.exited;
  if (status !== 0) throw new Error(`Cargo metadata for ${program.label} exited with ${status}`);
  const data = result.split("\n").findLast(line => line.startsWith('{"packages":'));
  if (!data) throw new Error(`No Cargo metadata for ${program.label}`);
  const metadata = JSON.parse(data) as Metadata;
  const fonts = metadata.packages.find(candidate => candidate.name === "typst-assets");
  if (fonts) typst = dirname(fonts.manifest_path);
  addProgram(inventory, metadata, program, program.workspace === "🌎️hub" ? source : engines);
}
const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--print", "sysroot"], { cwd: workspace, stdout: "pipe", stderr: "inherit" });
const compilerOutput = await new Response(compiler.stdout).text();
const sysroot = compilerOutput.split(/\r?\n/u).find(isAbsolute);
if (await compiler.exited !== 0 || !sysroot || !typst) throw new Error("Missing Rust or Typst license materials");
await mkdir(dirname(output), { recursive: true });
const receipt = join(workspace, ".cache/b/p/m/browser/release/modules/🖨️raster/🧾️receipt.json");
const componentSha256: string = existsSync(receipt) ? JSON.parse(await readFile(receipt, "utf8")).wasmSha256 : "";
const locks = Object.fromEntries(await Promise.all(config.locks.map(async folder => [join(folder, "Cargo.lock"), createHash("sha256").update(await readFile(join(folder === "🌎️hub" ? source : engines, folder, "Cargo.lock"))).digest("hex")])));
await writeFile(output, JSON.stringify({ inventory, sysroot, typst, source, engines, unlocked, locks, componentSha256 }));
console.log(`Wrote ${inventory.crates.length} crates and ${inventory.embedded.length} embedded files to ${relative(workspace, output)}`);
