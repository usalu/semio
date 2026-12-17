import assert from "node:assert/strict";
import { mkdir, symlink, link } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { buildAggregate, unitsPath, turnPath, sha } from "./mounted-worker-aggregate-bundle.ts";

const generated = join(import.meta.dir, "🗑️generated");
const capture = await Bun.file(join(generated, "raster-selection-prefix-release-capture.json")).json();
const content = await Bun.file(capture.receipt.path).text();
assert.equal(sha(content), capture.receipt.sha256, "Managed receipt digest changed");
const receipt = JSON.parse(content);
const sources = await buildAggregate();
const dependencyDir = join(generated, "aggregate-meta-deps");
await mkdir(dependencyDir, { recursive: true });
const available = new Map<string, Set<string>>();
const crateNames = new Map<string, string>();
for (const unit of receipt.units) {
  const name = unit.message.target.name;
  for (const artifact of unit.artifacts ?? []) {
    const path = receipt.strings[artifact.path];
    const wasm = path.replaceAll("\\", "/").includes("/wasm32-wasip2/") && path.endsWith(".rmeta");
    const macro = unit.message.target.kind.includes("proc-macro") && /\.(dylib|so|dll)$/.test(path);
    if ((!wasm && !macro) || !(await Bun.file(path).exists())) continue;
    const pkg = unit.message.package_id.match(/#([^@]+)@[^@]+$/)?.[1]?.replaceAll("-", "_");
    for (const key of new Set([name, pkg ?? name])) {
      const paths = available.get(key) ?? new Set<string>();
      paths.add(path);
      available.set(key, paths);
    }
    crateNames.set(path, name);
    const destination = join(dependencyDir, basename(path));
    try { await symlink(path, destination, "file"); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "EEXIST") continue;
      await link(path, destination);
    }
  }
}

const resolveRustc = Bun.spawn(["repo","tools","exec","--light","rustup","--","which","rustc"], { stdout:"pipe", stderr:"pipe" });
const [toolOutput, toolError, toolCode] = await Promise.all([new Response(resolveRustc.stdout).text(), new Response(resolveRustc.stderr).text(), resolveRustc.exited]);
assert.equal(toolCode, 0, toolError);
const rustc = toolOutput.split("\n").map(line => line.trim()).find(line => /[/\\]rustc(?:\.exe)?$/.test(line));
assert(rustc, "Rust compiler path missing");

const absolute = (text: string, dir: string) =>
  text.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, path) => "#[path = " + JSON.stringify(resolve(dir, path)) + "]");
const patched = new Map([
  ["semio_plugin_runtime_ops", { path: unitsPath, module: "pub mod ops_typed_operations" }],
  ["semio_plugin_reactor_turn", { path: turnPath, module: "mod poll_turn" }],
]);
const wasmUnits = new Map<string,any>();
for (const unit of receipt.units) {
  const pkg = unit.message.package_id.match(/#([^@]+)@[^@]+$/)?.[1]?.replaceAll("-", "_");
  if (pkg && unit.message.filenames.some((path: string)=>path.replaceAll("\\","/").includes("/wasm32-wasip2/") && path.endsWith(".rmeta")))
    wasmUnits.set(pkg,unit.message);
}
const dependencies = new Map<string,Array<{alias: string, packageName: string, explicit: boolean, optional: boolean}>>();
async function readDependencies(pkg: string) {
  const cached = dependencies.get(pkg);
  if (cached) return cached;
  const unit = wasmUnits.get(pkg);
  if (!unit) return [];
  const text = await Bun.file(unit.manifest_path).text();
  const body = text.split("\n[dependencies]")[1]?.split(/\n\[/)[0] ?? "";
  const rows = [...body.matchAll(/^([\w-]+)\s*=([^\n]*)/gm)].map(row => {
    const alias = row[1].replaceAll("-", "_");
    const explicit = row[2].match(/package\s*=\s*"([^"]+)"/)?.[1];
    return { alias, packageName: (explicit ?? alias).replaceAll("-", "_"), explicit: !!explicit, optional: /optional\s*=\s*true/.test(row[2]) };
  });
  dependencies.set(pkg,rows);
  return rows;
}

const changed = new Map<string,boolean>();
const chain: string[] = [];
const visiting = new Set<string>();
async function affected(pkg: string): Promise<boolean> {
  const prior = changed.get(pkg);
  if (prior !== undefined) return prior;
  assert(!visiting.has(pkg), "Unexpected normal dependency cycle: " + pkg);
  visiting.add(pkg);
  let rebuild = patched.has(pkg);
  for (const dep of await readDependencies(pkg)) {
    if (dep.optional && !available.has(dep.packageName)) continue;
    if (await affected(dep.packageName)) rebuild = true;
  }
  visiting.delete(pkg);
  changed.set(pkg,rebuild);
  if (rebuild) chain.push(pkg);
  return rebuild;
}
await affected("semio_plugin_reactor_turn");
assert(chain[0]==="semio_plugin_runtime_ops" && chain.at(-1)==="semio_plugin_reactor_turn","Changed crate closure");
console.log("Rebuilding receipt-native source closure:",chain.join(", "));

const overrides = new Map<string,string>();
for (const pkg of chain) {
  const unit=wasmUnits.get(pkg);
  assert(unit,"Missing exact receipt unit " + pkg);
  const manifest=unit.manifest_path, entry=resolve(unit.target.src_path), root=dirname(entry);
  const args: string[] = [];
  for(const dep of await readDependencies(pkg)) {
    const override=overrides.get(dep.packageName);
    if(override){args.push("--extern",dep.alias+"="+override);continue;}
    const paths=[...available.get(dep.packageName)??[]];
    if(!paths.length && dep.optional)continue;
    assert.equal(paths.length,1,"Expected one Wasm dependency for "+pkg+"/"+dep.alias);
    const externName=dep.explicit?dep.alias:crateNames.get(paths[0])??dep.alias;
    args.push("--extern",externName+"="+join(dependencyDir,basename(paths[0])));
  }
  let source=absolute(await Bun.file(entry).text(),root);
  const patch=patched.get(pkg);
  if(patch){
    const marker="#[path = "+JSON.stringify(resolve(patch.path))+"]\n"+patch.module+";";
    assert.equal(source.split(marker).length,2,"Crate root module anchor changed on "+pkg);
    const embedded=absolute(sources.get(patch.path)!.candidate,dirname(patch.path));
    source=source.replace(marker,()=>patch.module+" {\n"+embedded+"\n}");
  }
  const output=join(generated,"lib"+unit.target.name+"-aggregate.rmeta");
  const cfg=(unit.features??[]).flatMap((feature: string)=>["--cfg","feature="+JSON.stringify(feature)]);
  const compile=Bun.spawnSync([rustc,"--edition="+unit.target.edition,"--crate-type=lib","--crate-name",unit.target.name,
    "--target=wasm32-wasip2","--emit=metadata","-C","metadata=aggregate","-Awarnings",
    "-L","dependency="+dependencyDir,"-L","dependency="+generated,...cfg,...args,"-o",output,"-"],
  {stdin:Buffer.from(source),stdout:"pipe",stderr:"pipe",env:{...process.env,CARGO_MANIFEST_DIR:dirname(manifest),CARGO_PKG_VERSION:"0.1.0"}});
  assert.equal(compile.exitCode,0,compile.stderr.toString());
  overrides.set(pkg,output);
  console.log("Integrated Wasm crate metadata:",unit.target.name);
}
