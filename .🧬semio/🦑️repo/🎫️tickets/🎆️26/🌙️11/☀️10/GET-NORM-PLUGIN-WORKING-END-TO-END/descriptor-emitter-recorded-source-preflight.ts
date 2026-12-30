import { readFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const scanner = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const receipt = JSON.parse(await readFile(join(root, ".cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/compilation/receipt.json"), "utf8"));
const source = resolve(process.argv[2] ?? root);
const memory = scanner.createRustSourceAnalysisV1(12 * 1024 * 1024);
const cfg = ["unix", 'target_arch="aarch64"', 'target_family="unix"', 'target_os="macos"', 'target_vendor="apple"', 'target_env=""', 'target_endian="little"', 'target_pointer_width="64"', 'panic="unwind"'];
let checked = 0, failed = 0;
for (const { message } of receipt.units) {
  const entry = relative(receipt.cwd, message.target.src_path);
  if (isAbsolute(entry) || entry === ".." || entry.startsWith("../")) continue;
  const target = message.target.kind.includes("proc-macro") ? ["proc_macro"] : [];
  const features = message.features.map((feature: string) => "feature=" + JSON.stringify(feature));
  try {
    await scanner.readRustSourceClosureV1([join(source, entry)], source, [...cfg, ...target, ...features], async file => {
      try { return await readFile(file); } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
      }
    }, { manifestDirectory: dirname(join(source, relative(receipt.cwd, message.manifest_path))), generated: () => undefined, compilerGenerated: () => undefined }, memory, false);
    checked++;
  } catch (error) {
    failed++;
    console.error(message.target.name, error instanceof Error ? error.message : String(error));
  }
}
console.log(JSON.stringify({ checked, failed, recordedUnits: receipt.units.length }));
if (failed > 0) process.exitCode = 1;
