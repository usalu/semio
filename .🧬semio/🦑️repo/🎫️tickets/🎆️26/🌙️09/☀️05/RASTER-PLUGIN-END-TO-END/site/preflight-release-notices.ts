import { mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { addProgram, type Metadata } from "./release/crates.ts";
import { sha256 } from "./release/inventory.ts";
import type { Inventory } from "./release/laws.ts";
import { noticeText } from "./release/notices.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import config from "./release/release.json" with { type: "json" };

const [snapshot, hubLog, frameworkLog] = process.argv.slice(2);
if (!snapshot || !hubLog || !frameworkLog) throw new Error("Provide the retained snapshot and Hub and framework metadata transcripts");
const workspace = process.cwd();
const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
const inventory: Inventory = { source: { url: sourceOffer.url, licence: sourceOffer.licence }, crates: [], embedded: [] };
let typst: string | undefined;
for (const [folder, root, transcript] of [["🌎️hub", snapshot, hubLog], ["🧰️framework", workspace, frameworkLog]] as const) {
  const line = (await readFile(resolve(transcript), "utf8")).split("\n").findLast((row) => row.startsWith('{"packages":'));
  if (!line) throw new Error("Metadata transcript has no Cargo document");
  const metadata = JSON.parse(line) as Metadata & { workspace_root: string };
  if (await realpath(metadata.workspace_root) !== await realpath(join(root, folder))) throw new Error("Metadata transcript names another checkout");
  const fonts = metadata.packages.find(candidate => candidate.name === "typst-assets");
  if (fonts) typst = dirname(fonts.manifest_path);
  for (const program of config.programs.filter(program => program.workspace === folder)) addProgram(inventory, metadata, program, root);
}
const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--print", "sysroot"], { stdout: "pipe", stderr: "inherit" });
const sysroot = (await new Response(compiler.stdout).text()).split(/\r?\n/u).find(isAbsolute);
if (await compiler.exited !== 0 || !sysroot || !typst) throw new Error("Missing Rust or Typst licence inputs");
const emptySite = await mkdtemp(join(generated, "notice-"));
try {
  const text = noticeText(emptySite, { app: workspace, inventory, packages: config.packages, sysroot, typst });
  console.log(JSON.stringify({ crates: inventory.crates.length, embedded: inventory.embedded.length, noticeSha256: sha256(Buffer.from(text)) }));
} finally {
  await rm(emptySite, { recursive: true, force: true });
}
