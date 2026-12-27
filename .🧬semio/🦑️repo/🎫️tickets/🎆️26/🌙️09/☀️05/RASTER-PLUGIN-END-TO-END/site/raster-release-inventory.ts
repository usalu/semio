import { mkdir, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { addProgram, type Metadata } from "./release/crates.ts";
import type { Inventory } from "./release/laws.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import config from "./release/release.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const source = resolve(process.argv[2] ?? workspace);
const output = fileURLToPath(new URL("../🗑️generated/raster-release-inventory.json", import.meta.url));
const inventory: Inventory = {
  source: { url: sourceOffer.url, licence: sourceOffer.licence },
  crates: [],
  embedded: [],
};

let typst: string | undefined;
for (const program of config.programs) {
  console.log(`Inventory: ${program.label}`);
  const query = Bun.spawn([
    "repo", "cargo", "--store=shared", "--configuration=release", "--",
    "metadata", "--locked", "--format-version", "1",
    "--filter-platform", program.target, "--manifest-path", join(source, program.workspace, "Cargo.toml"),
  ], { cwd: workspace, stdout: "pipe", stderr: "inherit" });
  const result = await new Response(query.stdout).text();
  const status = await query.exited;
  if (status !== 0) throw new Error(`Cargo metadata for ${program.label} exited with ${status}`);
  const data = result.split("\n").findLast(line => line.startsWith('{"packages":'));
  if (!data) throw new Error(`No Cargo metadata for ${program.label}`);
  const metadata = JSON.parse(data) as Metadata;
  const fonts = metadata.packages.find(candidate => candidate.name === "typst-assets");
  if (fonts) typst = dirname(fonts.manifest_path);
  addProgram(inventory, metadata, program, source);
}
const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--print", "sysroot"], { cwd: workspace, stdout: "pipe", stderr: "inherit" });
const compilerOutput = await new Response(compiler.stdout).text();
const sysroot = compilerOutput.split(/\r?\n/u).find(isAbsolute);
if (await compiler.exited !== 0 || !sysroot || !typst) throw new Error("Missing Rust or Typst license materials");
await mkdir(dirname(output), { recursive: true });
await writeFile(output, JSON.stringify({ inventory, sysroot, typst }));
console.log(`Wrote ${inventory.crates.length} crates and ${inventory.embedded.length} embedded files to ${relative(workspace, output)}`);
