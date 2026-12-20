import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const source = resolve(process.argv[2] ?? workspace);
const nativeBuild = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build";
const { readRustSourceClosureV1 } = await import(join(workspace, nativeBuild, "📥️source/🟦️.ts"));
const targets = { darwin: "macos", linux: "linux", win32: "windows" } as const;
const target = targets[process.platform as keyof typeof targets];
if (!target) throw new Error(`Unsupported scheduler target ${process.platform}`);
const arch = { arm64: "aarch64", x64: "x86_64" }[process.arch as "arm64" | "x64"];
if (!arch) throw new Error(`Unsupported scheduler architecture ${process.arch}`);
const cfg = [target === "windows" ? "windows" : "unix", `target_os="${target}"`, `target_arch="${arch}"`, "debug_assertions"];
const inputs = await readRustSourceClosureV1([join(nativeBuild, "🎟️admission/🚪️standalone.rs")], source, cfg, async (path: string) => {
  try { return await readFile(path); }
  catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
});
console.log(`Scheduler source closure contains ${inputs.length} inputs`);
