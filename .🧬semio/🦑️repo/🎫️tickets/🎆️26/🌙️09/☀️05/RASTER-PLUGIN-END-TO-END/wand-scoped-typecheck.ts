import { readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { staged } from "./stage-wand-scoped-patch";

const generated = join(import.meta.dir, "🗑️generated");
const deps = join(generated, "clipboard-rust-metadata", "deps");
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
const args = ["--edition=2021", "--crate-type=lib", "--crate-name", "semio_framework_pixels", "--target=wasm32-wasip2", "--emit=metadata", "-Adead_code", "-Awarnings", "-L", `dependency=${deps}`,
  ...externs(["semio_framework_pixels_codecs", "semio_framework_value", "semio_framework_value_persistent", "semio_framework_2d"]), "-o", join(generated, "libwand-scoped-pixels.rmeta"), "-"];
const result = Bun.spawnSync([rustc, ...args], { stdin: Buffer.from(root), stdout: "ignore", stderr: "pipe", env: { ...process.env, CARGO_MANIFEST_DIR: resolve(dirname(pixelsRoot)), CARGO_PKG_VERSION: "0.1.0" } });
if (result.exitCode !== 0) throw new Error(result.stderr.toString());
console.log("Scoped pixels real dependency metadata passed");

const pipelineRoot = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-pipeline/🦀️.rs";
const sourcePath = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-source/🦀️.rs";
const pipeline = absolutePaths(await readFile(pipelineRoot, "utf8"), dirname(pipelineRoot)).replace(`#[path = ${JSON.stringify(resolve(sourcePath))}]\nmod pixel_source;`, `mod pixel_source {\n${absolutePaths(sourceMap.get(sourcePath)!, dirname(sourcePath))}\n}`);
if (!pipeline.includes("pub fn admit_scoped_pixels(")) throw new Error("Source overlay was not injected");
const pipelineNames = ["pack", "semio_s_artifact_raster_raster_host_retirement_bounds", "semio_framework_artifact_reference", "semio_framework_diagnostic", "semio_framework_job", "semio_framework_job_publication", "semio_os_kernel", "semio_framework_schema", "semio_framework_value", "semio_framework_value_native_owned", "semio_framework_value_derive", "semio_s_artifact_raster_raster_model", "semio_s_artifact_raster_raster_mutations", "semio_s_artifact_raster_raster_mutations_pixels", "semio_s_artifact_stdio_semio_image"];
const pipelineArgs = ["--edition=2021", "--crate-type=lib", "--crate-name", "semio_s_artifact_raster_raster_host_pixel_pipeline", "--target=wasm32-wasip2", "--emit=metadata", "-Adead_code", "-Awarnings", "-L", `dependency=${deps}`, ...externs([...pipelineNames, "semio_framework_pixels"]), "-o", join(generated, "libwand-scoped-pipeline.rmeta"), "-"];
const pipelineResult = Bun.spawnSync([rustc, ...pipelineArgs], { stdin: Buffer.from(pipeline), stdout: "ignore", stderr: "pipe", env: { ...process.env, CARGO_MANIFEST_DIR: resolve(dirname(pipelineRoot)), CARGO_PKG_VERSION: "0.1.0" } });
if (pipelineResult.exitCode !== 0) throw new Error(pipelineResult.stderr.toString());
console.log("Scoped Raster pixel pipeline real dependency metadata passed");
