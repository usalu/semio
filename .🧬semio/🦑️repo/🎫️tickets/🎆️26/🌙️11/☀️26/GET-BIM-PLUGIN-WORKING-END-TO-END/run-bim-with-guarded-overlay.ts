import { flatStage, stagePayload } from "./bim-stage-payload.ts";
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const landModule = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const stageModule = path.posix.dirname(landModule) + "/🎭️stage-run";
const loaded = new Map([
  [stageModule + "/🟦️.ts", "07956c7ba160caa7fc17c784bd8e2df18ff19d81abcb06dd49b11fb8b9ab0293"],
  [stageModule + "/⌨️command/🟦️.ts", "d54b631c6229eef51b9fb316a7ab81d20dc4637654b0f8821ce0980477d62628"],
]);
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const args = Bun.argv.slice(2);
const inspect = args[0] === "--inspect";
if (inspect) args.shift();
const [selected, expected, targetOption] = args;
const target = targetOption === undefined ? selected : targetOption.match(/^--overlay-directory=([a-z][a-z0-9-]*)$/)?.[1];
if (args.length < 2 || args.length > 3 || !/^[a-z][a-z0-9-]*$/.test(selected) || !/^[a-f0-9]{64}$/.test(expected) || target === undefined) {
  throw Error("Expected [--inspect] <stage id> <inventory sha256> [--overlay-directory=<existing stage directory>]");
}
const stage = path.join(import.meta.dir, "🗑️generated", target);
const flat = flatStage(stage);
const tree = path.join(stage, flat ? "objects" : "tree");
const manifest = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml";
const inventory = fs.readFileSync(path.join(stage, "inventory.json"));
if (sha(inventory) !== expected) throw Error("Guarded BIM source inventory changed");
const manifestData = JSON.parse(fs.readFileSync(path.join(stage, "stage.json"), "utf8"));
const entries: [string, string | null, string, string][] = JSON.parse(inventory.toString("utf8"));
if (manifestData.id !== selected || manifestData.version !== 1 || manifestData.lane !== "agent" || manifestData.deletes.length !== 0 ||
    entries.length !== Object.keys(manifestData.bases).length) throw Error("Guarded BIM stage metadata changed");
const onDisk = new Set(new Bun.Glob("**/*").scanSync({cwd: tree, dot: true, onlyFiles: true}));
const seen = new Set<string>();
const checkedObjects = new Set<string>();
for (const [file, live, staged] of entries) {
  if (file.split("/").some(part => part === "" || part === "." || part === "..") || file.includes("\\") ||
      manifestData.bases[file] !== live || seen.has(file) || (!flat && !onDisk.delete(file))) throw Error("Unexpected inventory entry: " + file);
  seen.add(file);
  if (flat && !checkedObjects.has(staged)) {
    if (!onDisk.delete(staged)) throw Error("Missing staged object: " + staged);
    checkedObjects.add(staged);
  }
  const postimage = stagePayload(stage, file, staged);
  if (!fs.lstatSync(postimage).isFile() || sha(fs.readFileSync(postimage)) !== staged) throw Error("Staged source changed: " + file);
  const source = fs.lstatSync(file, { throwIfNoEntry: false });
  if (live === null ? source !== undefined : !source?.isFile() || sha(fs.readFileSync(file)) !== live) {
    throw Error("Live source changed: " + file);
  }
}
if (onDisk.size !== 0 || !entries.some(([file]) => file === manifest)) throw Error("Guarded BIM stage is incomplete or has unlisted files");
const overlayModules = new Map();
for (const [file, digest] of loaded) {
  const contents = fs.readFileSync(path.join(import.meta.dir, "🗑️generated", "xv", "tree", file), "utf8");
  if (sha(contents) !== digest) throw Error("The overlay admission source changed");
  overlayModules.set(path.resolve(file), contents);
}

if (flat) {
  const source = fs.readFileSync(landModule, "utf8");
  if (sha(source) !== "a07577131e356d0a00f818476c30e6362fcbbe3a8bd6d53c12b69949d8bb1f10") throw Error("Flat stage reader source changed");
  const pathMap = JSON.stringify(Object.fromEntries(entries.map(([file, , digest]) => [file, digest])));
  const map = `const flatObjects: Record<string,string>|undefined=resolve(directory)===${JSON.stringify(path.resolve(stage))}?${pathMap}:undefined;`;
  const start = " const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,\"tree\"))),";
  const content = "  const content=readFileSync(join(directory,\"tree\",path)),after=landHashV1(content);";
  if (source.split(start).length !== 2 || source.split(content).length !== 2) throw Error("Flat stage reader anchors changed");
  const patched = source.replace(start,` ${map}\n const stage=readLandStageV1(directory),tree=new Set(flatObjects?Object.keys(flatObjects):treeFiles(join(directory,"tree"))),`)
    .replace(content,`  const content=readFileSync(flatObjects?join(directory,"objects",flatObjects[path]!):join(directory,"tree",path)),after=landHashV1(content);
  if(flatObjects&&after!==flatObjects[path])throw Error("Flat stage payload changed: "+path);`);
  overlayModules.set(path.resolve(landModule), patched);
}

if (inspect) {
  console.log(JSON.stringify({stage: selected, directory: target, inventory: expected, paths: entries.length, guardedModules: overlayModules.size}));
  process.exit(0);
}

const observed = new Set<string>();
plugin({ name: "exact-guarded-overlay", setup(builder) {
  builder.onLoad({filter: /land[\\/](?:🎭️stage-run[\\/](?:⌨️command[\\/])?)?🟦️\.ts$/u}, ({path}) => {
    const contents = overlayModules.get(path);
    if (contents === undefined) return;
    observed.add(path);
    return {contents,loader:"ts"};
  });
}});
const { runStageCliV1 } = await import(pathToFileURL(path.resolve(stageModule, "⌨️command", "🟦️.ts")).href);
if (observed.size !== overlayModules.size) throw Error("Guarded overlay was not loaded at the normal command boundary");
process.exitCode = await runStageCliV1(process.cwd(), [
  "cargo",stage,"--store=shared","--configuration=prototype","--",
  "check","--offline","--locked","--manifest-path",manifest,"-p","semio-s-artifact-bim-model-bim","-j","1",
], {...process.env,SEMIO_OFFLOAD:"never"});
