import {spawnSync} from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const [ownerPath, archivePath, rustupPath, sdkPath] = process.argv.slice(2);
const owner = fs.realpathSync(ownerPath), archive = fs.realpathSync(archivePath), compiler = fs.realpathSync(rustupPath);
const ticket = path.dirname(fileURLToPath(import.meta.url));
const generated = path.join(ticket, "🗑️generated");
const units = [
  ["semio-framework-process-owned-child", "cab43d18849561b2", "1c75b79cb1ca03ee"],
  ["semio-framework-process-identity", "a7c18e3e832add2c", "4e3b835ad4c361e1"],
  ["semio-framework-filesystem-workspace", "fe8f6ca1a616b2f8", "5767eeb84aa05f1c"],
  ["semio-framework-agent-sessions", "7f03caae7918ffc4", "dcfb16713b98be04"],
  ["semio-framework-hash", "b961b75b44180b75", "1813d3a286b7c930"],
  ["serde_json", "7f0f5633d8a6d4a9", "ac16355a48140e81"],
];
const bindings = new Map(units.map(([unit, lane, hash]) => {
  const name = unit.replaceAll("-", "_");
  const base = path.join(archive, unit, lane, "out", `lib${name}-${hash}`);
  const metadata = JSON.parse(fs.readFileSync(base + ".rmeta.semio-deps", "utf8"));
  if (![base + ".rmeta", base + ".rlib"].every(file => fs.lstatSync(file).isFile())) throw Error("Incomplete archive for " + unit);
  return [name, {hash, base, metadata}];
}));
for (const {metadata} of bindings.values()) {
  for (const [stem, expected] of metadata.dependencies) {
    const name = stem.slice(0, stem.lastIndexOf("-")), dependency = bindings.get(name);
    if (dependency && dependency.metadata.svh !== expected) throw Error("Incoherent retained dependency " + stem);
  }
}
const wrapper = `
pub mod repo_cli {
    pub mod installation {
        use std::path::PathBuf;
        pub fn active_installation() -> Option<(String, PathBuf)> { None }
        pub fn installation_root() -> Option<PathBuf> { None }
    }
    pub mod version {
        use std::path::{Path, PathBuf};
        pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;
        pub fn required_root(_: &Path) -> Result<&Path, String> { Err("probe has no launcher root".into()) }
        pub fn start_directory(_: Environment<'_>) -> Result<PathBuf, String> { Err("probe has no launcher root".into()) }
        pub fn bind_repository(_: &Path) {}
    }
    pub mod entrypoint { pub fn command_words(words: &[String]) -> &[String] { words } }
}
#[path = "${owner}/🦀️.rs"]
mod reinstall;
`;
fs.mkdirSync(generated, {recursive: true});
const scratch = fs.mkdtempSync(path.join(generated, "rc-"));
let failed;
try {
  const source = path.join(scratch, "probe.rs"), binary = path.join(scratch, "probe");
  fs.writeFileSync(source, wrapper);
  const dependencyPaths = fs.readdirSync(archive).flatMap(unit => {
    const directory = path.join(archive, unit);
    if (!fs.statSync(directory).isDirectory()) return [];
    return fs.readdirSync(directory).map(hash => path.join(directory, hash, "out")).filter(out => fs.existsSync(out));
  });
  const linker = path.join(path.dirname(path.dirname(compiler)), "lib/rustlib/aarch64-apple-darwin/bin/rust-lld");
  const env = {...process.env, SDKROOT: sdkPath, TMPDIR: scratch, TMP: scratch, TEMP: scratch};
  const args = ["--test", "--edition=2021", "-Adead_code", "-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + linker, source, "-o", binary];
  for (const {base} of bindings.values()) args.push(...[".rmeta", ".rlib"].map(ext => "--extern=" + path.basename(base).slice(3, path.basename(base).lastIndexOf("-")) + "=" + base + ext));
  args.push(...dependencyPaths.map(out => "-Ldependency=" + out));
  const compiled = spawnSync(compiler, args, {env, stdio: "inherit"});
  if (compiled.status !== 0) throw compiled.error ?? Error("Focused compile exit " + compiled.status);
  for (const name of ["reinstall::flight::tests::cancelling_live_install_settles_without_retry_or_publication",
    "reinstall::tests::the_flight_tee_keeps_both_streams_and_the_error_tail",
    "reinstall::tests::a_transient_end_of_the_install_child_is_repeated_with_a_doubling_pause_and_never_a_cancellation"]) {
    const tested = spawnSync(binary, [name, "--exact", "--nocapture"], {env, encoding: "utf8"});
    process.stdout.write(tested.stdout ?? "");
    process.stderr.write(tested.stderr ?? "");
    if (tested.status !== 0 || !tested.stdout?.includes("1 passed")) throw tested.error ?? Error("Focused check failed: " + name);
  }
} catch (error) { failed = error; }
finally {
  fs.rmSync(scratch, {force: true, recursive: true});
  try { fs.rmdirSync(generated); } catch (error) { if (error.code !== "ENOTEMPTY") throw error; }
}
if (failed) throw failed;
