const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const {spawnSync} = require("node:child_process");
const [native, codec, byteView, wire, boundary] = process.argv.slice(2);
const exact = (input, a, end) => {
  const offset = input.indexOf(a);
  const close = input.indexOf(end, offset);
  if (offset < 0 || close < 0) throw Error(a);
  return input.slice(offset, close);
};
const nativeSource = fs.readFileSync(native, "utf8");
const codecSource = fs.readFileSync(codec, "utf8");
const view = fs.readFileSync(byteView, "utf8").replace(/^\/\/!.*\n/m,"");
const originalWire = exact(fs.readFileSync(wire, "utf8"),"const MAGIC:","#[cfg(test)]");
const prepared = exact(nativeSource,"pub struct PreparedOriginalQuery","fn policy");
const frame = exact(nativeSource,"struct OriginalQueryFrame","impl VerifiedNativeArtifactCodec");
const runQuery = exact(nativeSource,"impl PreparedOriginalQuery","#[cfg(test)]");
const worker = exact(codecSource,"pub async fn interpret_off_worker","/// ⏲️ How often");
const lock = fs.readFileSync("Cargo.lock", "utf8");
const macroEntry = lock.split("\n\n").find(row => row.includes('name = "tokio-macros"'));
const synVersion = macroEntry.match(/"syn (\d+\.\d+\.\d+)"/)?.[1];
const version = name => name === "syn" && synVersion ? synVersion : lock.match(new RegExp('^name = "' + name + '"\\nversion = "([^"]+)"', "m"))[1];
const registryRoot = ".cache/b/r/m/cargo/home/registry/src";
const vendor = name => {
  const dir = name + "-" + version(name);
  const registry = fs.readdirSync(registryRoot).find(entry => fs.existsSync(path.join(registryRoot, entry, dir, "src", "lib.rs")));
  if (!registry) throw Error("missing pinned source " + dir);
  return path.join(registryRoot, registry, dir);
};
const channel = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains");
const rustcName = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchains).find(entry => entry.startsWith(channel) && fs.existsSync(path.join(toolchains, entry, "bin", rustcName)));
if (!installed) throw Error("missing pinned Rust compiler");
const rustc = path.join(toolchains, installed, "bin", rustcName);
const directory = path.join(path.dirname(boundary), "🗑️generated", "segmented-dispatch");
fs.mkdirSync(directory, { recursive: true });
const out = name => path.join(directory, name);
const dependencies = new Map();
const run = (binary, args) => {
  const result = spawnSync(binary, args, { stdio: "inherit" });
  if (result.status !== 0) throw Error("test command exited " + (result.status ?? result.error));
};
const rustName = name => name.replaceAll("-", "_");
const externs = list => list.flatMap(name => ["--extern", rustName(name) + "=" + dependencies.get(name)]);
const compile = (name, features, needs, macros = false, extra = []) => {
  const manifest = fs.readFileSync(path.join(vendor(name), "Cargo.toml"), "utf8");
  const edition = manifest.match(/^edition = "([^"]+)"/m)?.[1] ?? "2018";
  const prefix = macros && process.platform === "win32" ? "" : "lib";
  const extension = macros ? ({ darwin: ".dylib", win32: ".dll" }[process.platform] ?? ".so") : ".rlib";
  const target = out(prefix + rustName(name) + extension);
  run(rustc, ["--crate-name", rustName(name), "--crate-type=" + (macros ? "proc-macro" : "rlib"), "--edition=" + edition, "--cap-lints=allow", "-L", "dependency=" + directory, ...features.flatMap(feature => ["--cfg", 'feature="' + feature + '"']), ...extra, ...externs(needs), path.join(vendor(name), "src", "lib.rs"), "-o", target]);
  dependencies.set(name, target);
};
try {
  compile("unicode-ident", [], []);
  compile("pin-project-lite", [], []);
  compile("proc-macro2", ["proc-macro"], ["unicode-ident"], false, ["--cfg", "wrap_proc_macro"]);
  compile("quote", ["proc-macro"], ["proc-macro2"]);
  compile("syn", ["clone-impls", "derive", "full", "parsing", "printing", "proc-macro"], ["proc-macro2", "quote", "unicode-ident"]);
  compile("tokio-macros", [], ["proc-macro2", "quote", "syn"], true, ["--extern", "proc_macro"]);
  compile("tokio", ["macros", "rt", "sync", "time"], ["pin-project-lite", "tokio-macros"]);
  fs.writeFileSync(out("check.rs"), [
    fs.readFileSync(boundary, "utf8"),
    "mod byte_view {\n"+view+"}",
    "use byte_view::GuestRelayBytes;",
    "pub mod original_query_wire {\n"+originalWire+"}",
    "use original_query_wire::{OriginalQueryWire,HEADER_BYTES};",
    prepared,frame,runQuery,worker
  ].join("\n"));
  const binary = out(process.platform === "win32" ? "check.exe" : "check");
  run(rustc, ["--edition=2024", "-A", "warnings", "-L", "dependency=" + directory, ...externs(["tokio"]), out("check.rs"), "-o", binary]);
  run(binary, []);
} finally {
  fs.rmSync(directory, { recursive: true, force: true });
}
