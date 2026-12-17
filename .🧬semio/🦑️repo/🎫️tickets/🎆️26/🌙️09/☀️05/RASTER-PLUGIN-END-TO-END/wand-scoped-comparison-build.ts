import { readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { staged } from "./stage-wand-scoped-patch";

const generated = join(import.meta.dir, "🗑️generated");
const deps = join(generated, "wasm-clipboard-runtime-deps");
const sourceMap = new Map(staged);
const rustc = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";
const pixelsRoot = "🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/🦀️.rs";
const pixelsEditing = "🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs";
const absolutePaths = (text: string, dir: string) => text.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, relative) => `#[path = ${JSON.stringify(resolve(dir, relative))}]`);
const depsFiles = await readdir(deps);
function externs(names: string[]) {
  return names.flatMap(name => {
    const file = depsFiles.find(value => value.startsWith(`lib${name}-`) && (value.endsWith(".rmeta") || value.endsWith(".dylib")));
    if (!file) throw new Error(`Missing ${name}`);
    return ["--extern", `${name}=${join(deps, file)}`];
  });
}
const originalRoot = await readFile(pixelsRoot, "utf8");
const editing = absolutePaths(sourceMap.get(pixelsEditing)!, dirname(pixelsEditing));
const root = absolutePaths(originalRoot, dirname(pixelsRoot)).replace(
  `#[path = ${JSON.stringify(resolve(dirname(pixelsRoot), "../../✍️editing/🦀️.rs"))}]\npub mod editing;`,
  `pub mod editing {\n${editing}\n}`,
);
if (!root.includes("pub fn advance_scoped(")) throw new Error("Scoped editing overlay was not injected");
const args = ["--edition=2021", "--crate-type=lib", "--crate-name", "semio_framework_pixels", "--target=wasm32-wasip2", "--emit=link", "-Adead_code", "-Awarnings", "-L", `dependency=${deps}`,
  ...externs(["semio_framework_pixels_codecs", "semio_framework_value", "semio_framework_value_persistent", "semio_framework_2d"]), "-o", join(generated, "libwand-scoped-pixels.rlib"), "-"];
const result = Bun.spawnSync([rustc, ...args], { stdin: Buffer.from(root), stdout: "ignore", stderr: "pipe", env: { ...process.env, CARGO_MANIFEST_DIR: resolve(dirname(pixelsRoot)), CARGO_PKG_VERSION: "0.1.0" } });
if (result.exitCode !== 0) throw new Error(result.stderr.toString());
console.log("Scoped pixels real dependency metadata passed");


const fixture = join(import.meta.dir, "wand-scoped-comparison.rs");
const binary = join(generated, "wand-scoped-comparison.wasm");
const compare = Bun.spawnSync([rustc, "--edition=2021", "--target=wasm32-wasip2", "-L", "dependency="+deps, "--extern", "semio_framework_pixels="+join(generated, "libwand-scoped-pixels.rlib"), "-o", binary, fixture], {stdout:"ignore",stderr:"pipe"});
if(compare.exitCode!==0) throw new Error(compare.stderr.toString());
console.log("Built scoped comparison Wasm component");
