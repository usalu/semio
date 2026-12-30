import {mkdirSync, mkdtempSync, readdirSync, statSync, symlinkSync} from "node:fs";
import {resolve, join} from "node:path";

const [ticket, lane, source] = process.argv.slice(2);
const packagePath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command";
const manifest = await Bun.file(join(source, packagePath, "📦️packages/🦀️rust/Cargo.toml")).text();
const packages = resolve(lane, "debug/build");
const generated = resolve(ticket, "🗑️generated");
mkdirSync(generated, {recursive: true});
const artifacts = mkdtempSync(join(generated, "retained-command-typecheck-"));
const libraries = new Map<string, {path: string; name: string; stamp: number}[]>();
for (const name of readdirSync(packages)) {
  const values = [];
  for (const hash of readdirSync(join(packages, name))) {
    const output = join(packages, name, hash, "out");
    let entries;
    try { entries = readdirSync(output); } catch { continue; }
    for (const file of entries) {
      if (!file.endsWith(".rmeta") && !file.endsWith(".dylib")) continue;
      const path = join(output, file);
      symlinkSync(path, join(artifacts, file));
      values.push({path, name: file, stamp: statSync(path).mtimeMs});
    }
  }
  libraries.set(name, values);
}
const arguments_ = ["--crate-name", "semio_plugin_retained_command", "--crate-type=lib",
  "--edition=2021", "--emit=metadata", "--cfg", 'feature="artifact-app-testing"', "-Awarnings",
  "-L", "dependency=" + artifacts, "-o", join(artifacts, "retained.rmeta")];
for (const line of manifest.split("[dependencies]")[1].split("[dev-dependencies]")[0].split("\n")) {
  const alias = line.match(/^([\w-]+) =/)?.[1];
  if (!alias) continue;
  const name = line.match(/package = "([^"]+)"/)?.[1] ?? alias;
  const matches = libraries.get(name) ?? libraries.get(name.replaceAll("_", "-")) ?? [];
  if (!matches.length) throw Error("No built library for " + name);
  const preferred = name === "semio-framework-job"
    ? matches.find(value => value.name.includes("0e0ad3dc7c764d8c")) 
    : undefined;
  const library = preferred ?? matches.sort((a, b) => b.stamp - a.stamp)[0];
  console.log(alias, library.name);
  arguments_.push("--extern", alias.replaceAll("-", "_") + "=" + library.path);
}
arguments_.push(resolve(source, packagePath, "🦀️.rs"));
const child = Bun.spawn(["repo", "tools", "exec", "rustc", "--", ...arguments_], {stdout:"inherit", stderr:"inherit"});
process.exitCode = await child.exited;
