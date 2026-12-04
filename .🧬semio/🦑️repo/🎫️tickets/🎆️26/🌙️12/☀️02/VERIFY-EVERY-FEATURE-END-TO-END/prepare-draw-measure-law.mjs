import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const original = resolve(root, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📦️packages/🦀️rust/Cargo.toml");
const output = new URL("./🗑️generated/draw-measure-law/", import.meta.url);
const framework = await readFile(resolve(root, "🧰️framework/Cargo.toml"), "utf8");
const workspace = await readFile(resolve(root, "Cargo.toml"), "utf8");
const packageVersion = workspace.split("[workspace.package]")[1]?.match(/^rust-version\s*=\s*"([^"]+)"/m)?.[1];
const lintStart = framework.indexOf("[workspace.lints.rust]");
const lintEnd = framework.indexOf("[workspace.dependencies.semio-ui-contract-values]");
if (!packageVersion || lintStart < 0 || lintEnd <= lintStart) throw new Error("Missing framework package settings");

const manifest = (await readFile(original, "utf8"))
  .replace(/^workspace = .*\r?\n/mu, "")
  .replace("rust-version.workspace = true", `rust-version = "${packageVersion}"`)
  .replace(/path = "([^"]+)"/gu, (_, path) => `path = "${resolve(dirname(original), path).replaceAll("\\", "/")}"`);
await mkdir(output, { recursive: true });
await writeFile(new URL("Cargo.toml", output), manifest + "\n[workspace]\nresolver = \"2\"\n" + framework.slice(lintStart, lintEnd));
await copyFile(resolve(root, "🧰️framework/Cargo.lock"), new URL("Cargo.lock", output));
