import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { addProgram, type Metadata } from "./release/crates.ts";
import { matchRasterEngineAssetsV1, readRasterEngineAssetsV1, readRasterEngineProgramsV1 } from "./release/engine-assets.ts";
import type { Inventory } from "./release/laws.ts";
import { assertRasterLicenseSourceV1, rasterNativeLockPathV1, readRasterSourceRosterV1 } from "./release/license-source.ts";
import { parseComponentReceiptV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import config from "./release/release.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const source = resolve(process.argv[2] ?? workspace);
/** 🧱️ The engines were built from the checkout, not from the program's snapshot, so their locks may be read from another tree. */
const engines = resolve(process.argv[3] ?? source);
/** 🔓️ A stale engine lock is resolved in place for a local proof only; the inventory says so and no publication accepts it. */
const flags = process.argv.slice(4);
const unlocked = flags.includes("--unlocked-engines");
const componentModule = flags.find(flag => flag.startsWith("--component-module="))?.slice("--component-module=".length);
const moduleDirectory = resolve(componentModule ?? join(workspace, ".cache/b/p/m/browser/release/modules/🖨️raster"));
const receipt = parseComponentReceiptV1(await readFile(join(moduleDirectory, "🧾️receipt.json"), "utf8"));
if (receipt.pluginId !== "raster" || receipt.profile !== "release") throw new Error("Raster release component receipt required");
const sourceRoster = await readRasterSourceRosterV1(moduleDirectory);
const nativeLockSha256 = createHash("sha256").update(await readFile(join(source, rasterNativeLockPathV1))).digest("hex");
assertRasterLicenseSourceV1(receipt.wasmSha256, nativeLockSha256, receipt, sourceRoster);
const distribution = flags.find(flag => flag.startsWith("--distribution="))?.slice("--distribution=".length);
const enginePackages = flags.find(flag => flag.startsWith("--engine-packages="))?.slice("--engine-packages=".length);
if (Boolean(distribution) !== Boolean(enginePackages)) throw new Error("Provide both the Raster distribution and its engine packages");
const engineAssets = distribution ? await readRasterEngineAssetsV1(resolve(distribution)) : undefined;
const selected = engineAssets && enginePackages ? new Set(matchRasterEngineAssetsV1(engineAssets, await readRasterEngineProgramsV1(resolve(enginePackages), config.programs))) : undefined;
if (selected && !selected.size) throw new Error("No engine Wasm assets were found in the Raster distribution");
const programs = config.programs.filter(program => !selected || !("enginePackage" in program) || selected.has(program.label));
const componentSource = flags.find(flag => flag.startsWith("--component-source="))?.slice("--component-source=".length);
if (distribution && (!componentSource || !/^[a-f0-9]{64}$/u.test(componentSource) || engines !== resolve(workspace))) {
  throw new Error("Integrated license inventory requires the held component source digest and live engine checkout");
}
const lockFolders = [...new Set(programs.map(program => program.workspace))];
const readLocks = async (): Promise<Record<string, string>> => Object.fromEntries(await Promise.all(lockFolders.map(async folder => [
  `${folder}/Cargo.lock`,
  createHash("sha256").update(await readFile(join(folder === "🌎️hub" ? source : engines, folder, "Cargo.lock"))).digest("hex"),
])));
const locks = await readLocks();
if (locks[rasterNativeLockPathV1] !== nativeLockSha256) throw new Error("Raster dependency lock changed before license inventory");
const output = fileURLToPath(new URL("../🗑️generated/raster-release-inventory.json", import.meta.url));
const inventory: Inventory = {
  source: { url: sourceOffer.url, licence: sourceOffer.licence },
  crates: [],
  embedded: [],
};

let typst: string | undefined;
const graphs = new Map<string, Metadata>();
for (const program of programs) {
  console.log(`Inventory: ${program.label}`);
  const root = resolve(program.workspace === "🌎️hub" ? source : engines, program.workspace);
  const key = `${root} ${program.target}`;
  let metadata = graphs.get(key);
  if (!metadata) {
    const target = program.workspace === "🌎️hub" ? "hub" : program.workspace === "🧰️framework" ? "framework" : "workspace";
    const command = distribution
      ? ["repo", "dev", "browser-site", "raster", "release", `--dependency-metadata=${target}`, ...(target === "hub" ? [`--component-source=${componentSource}`] : [])]
      : ["repo", "cargo", "--store=shared", "--configuration=release", "--", "metadata", "--offline",
        ...(unlocked && program.workspace !== "🌎️hub" ? [] : ["--locked"]), "--format-version", "1",
        "--filter-platform", program.target, "--manifest-path", join(root, "Cargo.toml")];
    const query = Bun.spawn(command, { cwd: workspace, stdout: "pipe", stderr: "inherit" });
    const result = await new Response(query.stdout).text();
    const status = await query.exited;
    if (status !== 0) throw new Error(`Cargo metadata for ${program.label} exited with ${status}`);
    const data = result.split("\n").findLast(line => line.startsWith('{"packages":'));
    if (!data) throw new Error(`No Cargo metadata for ${program.label}`);
    metadata = JSON.parse(data) as Metadata & { workspace_root?: string };
    if (distribution && (!("workspace_root" in metadata) || typeof metadata.workspace_root !== "string" || await realpath(metadata.workspace_root) !== await realpath(root))) {
      throw new Error(`Cargo reported a different source workspace for ${program.label}`);
    }
    graphs.set(key, metadata);
  }
  const fonts = metadata.packages.find(candidate => candidate.name === "typst-assets");
  if (fonts) typst = dirname(fonts.manifest_path);
  addProgram(inventory, metadata, program, program.workspace === "🌎️hub" ? source : engines);
}
const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--print", "sysroot"], { cwd: workspace, stdout: "pipe", stderr: "inherit" });
const compilerOutput = await new Response(compiler.stdout).text();
const sysroot = compilerOutput.split(/\r?\n/u).find(isAbsolute);
if (await compiler.exited !== 0 || !sysroot || !typst) throw new Error("Missing Rust or Typst license materials");
await mkdir(dirname(output), { recursive: true });
const componentSha256 = receipt.wasmSha256;
const currentLocks = await readLocks();
for (const [lock, digest] of Object.entries(locks)) {
  if (currentLocks[lock] !== digest && (!unlocked || lock === rasterNativeLockPathV1)) throw new Error(`The dependency lock changed during license inventory: ${lock}`);
}
const pending = await mkdtemp(join(dirname(output), "i-"));
try {
  const file = join(pending, "inventory.json");
  await writeFile(file, JSON.stringify({ inventory, sysroot, typst, source, engines, unlocked, locks: currentLocks, componentSha256, componentSource, engineAssets }));
  await rename(file, output);
} finally {
  await rm(pending, { recursive: true, force: true });
}
console.log(`Wrote ${inventory.crates.length} crates and ${inventory.embedded.length} embedded files to ${relative(workspace, output)}`);
