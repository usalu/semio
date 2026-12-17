/** 🧪️ Profiles the exact current paged JPEG decoder against the browser fixture and independent Sharp pixels. */
import { dirname, join, resolve } from "node:path";
import { mkdir } from "node:fs/promises";

const out = join(import.meta.dir, "🗑️generated", "jpeg-paged");
await mkdir(out, { recursive: true });
const lane = resolve(".cache/b/r/m/u/l/qf3ff80/prototype/build");
const directories = new Set<string>();
for await (const path of new Bun.Glob("**/*.{rmeta,rlib,dylib}").scan(lane)) directories.add(dirname(join(lane, path)));
const libraries = [];
for (const name of ["value", "value-persistent"]) {
  const pattern = "semio-framework-" + name + "/*/out/libsemio_framework_" + name.replace("-", "_") + "-*.rlib";
  const candidates = Array.from(new Bun.Glob(pattern).scanSync(lane)).filter(path => path.includes("/" + path.split("-").at(-1)?.slice(0, -5) + "/"));
  libraries.push(candidates.map(path => join(lane, path)));
}
const pixels = resolve("🧰️framework/🔨️modules/🔲️pixels");
const source = await Bun.file(join(pixels, "🦀️.rs")).text();
const start = source.indexOf("#[derive(Clone, Debug, PartialEq, Eq, Default, semio_framework_value::RetireOwned)]\npub struct RasterImage");
const end = source.indexOf("//#endregion RasterImage", start);
if (start < 0 || end < 0) throw Error("Live raster definitions changed");
const effect = resolve("🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs");
const decoder = join(pixels, "📸️jpeg", "📥️decode", "🦀️.rs");
const harness = (await Bun.file(join(import.meta.dir, "live-jpeg-profile.rs")).text()).replace('#[path = "effect.rs"]', "#[path = " + JSON.stringify(effect) + "]");
const root = join(out, "live-jpeg-profile.rs");
await Bun.write(root, source.slice(start, end) + "\n#[path = " + JSON.stringify(decoder) + "] mod jpeg;\n" + harness);
const binary = join(out, "live-jpeg-profile");
let success = false;
compileLoop: for (const value of libraries[0]!) for (const persistent of libraries[1]!) {
  const args = ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", "-O", "--crate-name", "live_jpeg_profile",
    root, "-o", binary, ...[...directories].map(path => "-Ldependency=" + path)];
  for (const [name, path] of [["semio_framework_value", value], ["semio_framework_value_persistent", persistent]]) {
    args.push("--extern", name + "=" + path!.replace(/\.rlib$/, ".rmeta"), "--extern", name + "=" + path);
  }
  const compiler = process.env.DRAW_PROFILE_RUSTC;
  if (!compiler) throw Error("Pin the native compiler selected by repo rustup");
  const compile = Bun.spawnSync([compiler, ...args.slice(3)], { stdout: "pipe", stderr: "pipe" });
  if (compile.exitCode === 0) { success = true; break compileLoop; }
  console.error("Candidate compiler witness", value, persistent, new TextDecoder().decode(compile.stderr).slice(0, 4000));
}
if (!success) throw Error("No matching pinned native companions for live JPEG");
const run = Bun.spawnSync([binary, join(out, "browser.jpg"), join(out, "browser.rgba")], { stdout: "inherit", stderr: "inherit" });
process.exitCode = run.exitCode ?? 1;
