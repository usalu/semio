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
const linkOnly = args[0] === "--link-only";
if (inspect || linkOnly) args.shift();
const [selected, expected, ...options] = args;
const directoryOptions=options.filter(value=>value.startsWith("--overlay-directory="));
const targetOptions=options.filter(value=>value.startsWith("--target="));
const fleetOptions=options.filter(value=>value==="--fleet-cargo");
const target=directoryOptions.length===0?selected:directoryOptions[0].match(/^--overlay-directory=([a-z][a-z0-9-]*)$/)?.[1];
const route=targetOptions.length===0?"bim-check":targetOptions[0].slice("--target=".length);
if (args.length<2||directoryOptions.length>1||targetOptions.length>1||fleetOptions.length>1||options.length!==directoryOptions.length+targetOptions.length+fleetOptions.length||
  !/^[a-z][a-z0-9-]*$/.test(selected)||!/^[a-f0-9]{64}$/.test(expected)||target===undefined||
  !["bim-check","stdio-scan-check","stdio-scan-test","stdio-model-test","stdio-registered-test"].includes(route)) {
  throw Error("Expected [--inspect|--link-only] <stage id> <inventory sha256> [--overlay-directory=<stage>] [--target=<native check or test>] [--fleet-cargo]");
}
const stage = path.join(import.meta.dir, "🗑️generated", target);
const flat = flatStage(stage);
const tree = path.join(stage, flat ? "objects" : "tree");
const manifest = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml";
const scannerManifest="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/📦️packages/🦀️rust/Cargo.toml";
const modelManifest="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml";
const registeredManifest="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/📦️packages/🦀️rust/Cargo.toml";
const nativePins:Record<string,string>={[modelManifest]:"c6390e12f79433fd5d1ffb9aac538dd0d03afb4249de5507c450cf3cbca49f7e","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/📦️packages/🦀️rust/Cargo.toml":"368a62370063065fe6bdd51ff1d7b61299ccf4080122e695864dd049312e39b7","✏️s/🔌️plugins/🗄️stdio/Cargo.toml":"442633b7524671bb955b51070e5d3cc4bf6e39b82298df65ec29892bc3a8e7e8","✏️s/🔌️plugins/🗄️stdio/Cargo.lock":"e361197545d7ce4deb1d12aea7533587272405e9e9acada0c9e2fe8d1b771746","🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/📦️packages/🦀️rust/Cargo.toml":"ec319ff9ed41b357b2c27e7374f11739b78ea469c769542c4b04de3b3c7562d9","🌎️hub/Cargo.toml":"6c8dd75bd1e7b51f4f84ecf6311a4771261a3d5b100ff14c2004c101e405db36"};
const scannerInputs=[scannerManifest,"✏️s/🔌️plugins/🗄️stdio/Cargo.toml","✏️s/🔌️plugins/🗄️stdio/Cargo.lock"];
const modelInputs=[modelManifest,...scannerInputs.slice(1)];
const registeredInputs=[registeredManifest,"🌎️hub/Cargo.toml"];
const inputs=route.startsWith("stdio-scan-")?scannerInputs:route==="stdio-model-test"?modelInputs:route==="stdio-registered-test"?registeredInputs:[];
for(const file of inputs){if(sha(fs.readFileSync(file))!==nativePins[file])throw Error("Native workspace input changed: "+file);}
const cargoTarget=route==="stdio-scan-check"?["check","--tests","--manifest-path",scannerManifest,"-p","semio-s-artifact-stdio-ifc-4"]:
  route==="stdio-scan-test"?["test","--manifest-path",scannerManifest,"-p","semio-s-artifact-stdio-ifc-4","--lib","part21_paged"]:
  route==="stdio-model-test"?["test","--manifest-path",modelManifest,"-p","semio-s-artifact-stdio-ifc-4-model","--lib","snapshot::"]:
  route==="stdio-registered-test"?["test","--manifest-path",registeredManifest,"-p","semio-hub-stdio-bim","--test","registered_surfaces","--test","ifc_round_trip"]:
  ["check","--manifest-path",manifest,"-p","semio-s-artifact-bim-model-bim"];
const [verb,...targetArgs]=cargoTarget;
const cargoArgs=[verb,"--offline","--locked","-j","1",...targetArgs];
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
const {nativeImageBudgetProbe, nativeImageBuildFiles} = await import("./verify-bim-live-native-image-budget-link-2240.ts");
if (flat && nativeImageBuildFiles.some(({relative}) => seen.has(relative))) throw Error("Toolchain repair conflicts with product inventory");
const toolchainEdits = nativeImageBuildFiles.filter(({base, digest}) => base !== digest);
const liveToolchain = nativeImageBuildFiles.filter(({base, digest}) => base === digest);
const buildPaths = entries.length + (flat ? toolchainEdits.length : 0);
const buildReceipt = sha(JSON.stringify({product: expected, toolchain: flat ? nativeImageBudgetProbe.manifest : null}));
const fleetEntry = fleetOptions.length === 0 ? undefined : await (await import("./verify-bim-native-cargo-registry-parity.mjs")).verifiedFleetCargoEntry();
const overlayModules = new Map();
for (const [file, digest] of loaded) {
  const contents = fs.readFileSync(path.join(import.meta.dir, "🗑️generated", "xv", "tree", file), "utf8");
  if (sha(contents) !== digest) throw Error("The overlay admission source changed");
  let runtimeSource = contents;
  if (file === stageModule + "/🟦️.ts") {
    const warning = 'if(stale>0)notice(text("progress.stale",{count:stale}));';
    const release = "  await releaseAssembly();";
    const launch = "  return await body(overlay,changeset,policy,patch!==undefined,livePatch);";
    if (contents.split(warning).length !== 2 || contents.split(release).length !== 2 || contents.split(launch).length !== 2) throw Error("Guarded stage drift-check anchors changed");
    const verifyFleet = fleetEntry ? `  {const native=${JSON.stringify(fleetEntry)},actual=lstatSync(native.path),gate=JSON.parse(readFileSync(native.gatePath,"utf8")); if(!actual.isFile()||actual.dev!==native.dev||actual.ino!==native.ino||actual.size!==native.size||actual.mtimeMs!==native.mtimeMs||gate.version!==1||gate.ok!==true||gate.sha256!==native.binary||landHashV1(readFileSync(native.registryPath))!==native.registry)throw Error("Fleet Cargo entry changed while preparing compiler overlay");}\n` : "";
    const verifyLiveToolchain = `for(const input of ${JSON.stringify(liveToolchain)}) {const source=join(request.root,input.relative);if(!lstatSync(source).isFile()||landHashV1(readFileSync(source))!==input.digest)throw Error("Live compiler toolchain input changed: "+input.relative);}`;
    const verify = verifyFleet + verifyLiveToolchain + '  for(const entry of changeset.entries){throwIfCancelled(request.signal);const target=join(overlay,entry.path);if(entry.op!=="write"||!lstatSync(target).isFile()||landHashV1(readFileSync(target))!==entry.after)throw Error("Guarded compiler overlay changed: "+entry.path);}\n' +
      '  notice("Guarded compiler overlay verified ("+changeset.entries.length+" files)");\n';
    runtimeSource = contents.replace(warning, 'if(stale>0)throw Error("Guarded overlay inputs changed while waiting for capacity");')
      .replace(release, verify + release)
      .replace(launch, '  if(landBaseProblemsV1(request.root,changeset).length>0)throw Error("Guarded overlay inputs changed before Cargo admission");\n' + verifyLiveToolchain + '\n' + launch);
  }
  overlayModules.set(path.resolve(file), runtimeSource);
}

if (flat) {
  const source = fs.readFileSync(landModule, "utf8");
  if (sha(source) !== "a07577131e356d0a00f818476c30e6362fcbbe3a8bd6d53c12b69949d8bb1f10") throw Error("Flat stage reader source changed");
  const stagedObjects = entries.map(([file, , digest]) => [file, {object: stagePayload(stage, file, digest), digest}]);
  const toolchainObjects = toolchainEdits.map(({relative, object, digest}) => [relative, {object, digest}]);
  const pathMap = JSON.stringify(Object.fromEntries([...stagedObjects, ...toolchainObjects]));
  const toolchainBases = JSON.stringify(Object.fromEntries(toolchainEdits.map(({relative, base}) => [relative, base])));
  const map = `const flatObjects: Record<string,{object:string,digest:string}>|undefined=resolve(directory)===${JSON.stringify(path.resolve(stage))}?${pathMap}:undefined;`;
  const start = " const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,\"tree\"))),";
  const content = "  const content=readFileSync(join(directory,\"tree\",path)),after=landHashV1(content);";
  if (source.split(start).length !== 2 || source.split(content).length !== 2) throw Error("Flat stage reader anchors changed");
  const countLimit = " if(entries.length>limits.limits.maximumEntries)throw refuseLandV1(\"invalid\",\"entries.too-many\",{maximum:limits.limits.maximumEntries,count:entries.length});";
  if (source.indexOf(countLimit) < 0 || !source.slice(source.indexOf("export function landChangesetV1"),source.indexOf("export function landVerifyChangesetV1")).includes(countLimit)) throw Error("Guarded stage count anchor changed");
  const boundedCount = ' const maximumEntries=flatObjects?Object.keys(flatObjects).length:limits.limits.maximumEntries;\n if(entries.length>maximumEntries)throw refuseLandV1("invalid","entries.too-many",{maximum:maximumEntries,count:entries.length});';
  const patched = source.replace(countLimit,boundedCount).replace(start,` ${map}\n const rawStage=readLandStageV1(directory),stage=flatObjects?{...rawStage,bases:{...rawStage.bases,...${toolchainBases}}}:rawStage,tree=new Set(flatObjects?Object.keys(flatObjects):treeFiles(join(directory,"tree"))),`)
    .replace(content,`  const object=flatObjects?.[path],content=readFileSync(object?.object??join(directory,"tree",path)),after=landHashV1(content);
  if(object&&after!==object.digest)throw Error("Flat stage payload changed: "+path);`);
  overlayModules.set(path.resolve(landModule), patched);
}

if (inspect) {
  console.log(JSON.stringify({stage: selected, directory: target, inventory: expected, paths: entries.length, buildPaths, buildReceipt, fleetCargo: fleetEntry?.binary, guardedModules: overlayModules.size, route, cargoArgs, verifiedWorkspaceInputs:inputs.length}));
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
if (observed.size !== overlayModules.size || typeof runStageCliV1 !== "function") throw Error("Guarded overlay was not loaded at the normal command boundary");
if (linkOnly) {
  const cargo = await import(pathToFileURL(path.resolve(stageModule, "🦀️cargo", "🟦️.ts")).href);
  const capacity = await import(pathToFileURL(path.resolve(stageModule, "..", "..", "🌡️host-capacity", "🟦️.ts")).href);
  if (typeof cargo.stageCargoV1 !== "function" || typeof capacity.reserveRootCommandCapacityV1 !== "function") {
    throw Error("The lazy Cargo or capacity entry is unavailable");
  }
  const land = await import(pathToFileURL(path.resolve(landModule)).href);
  const compiled = land.landChangesetV1(stage);
  if (compiled.entries.length !== buildPaths || (flat && toolchainEdits.some(({relative, digest}) => sha(compiled.bytes.get(relative) ?? "") !== digest))) {
    throw Error("Compiler overlay omitted an authenticated toolchain input");
  }
  console.log(JSON.stringify({stage: selected, inventory: expected, buildReceipt, buildPaths, materializedToolchainInputs: flat ? toolchainEdits.length : 0, liveToolchainInputs: liveToolchain.length, fleetCargo: fleetEntry?.binary, route, loadedStageModules: observed.size, cargoEntryLinked: true, capacityEntryLinked: true, ...nativeImageBudgetProbe}));
  process.exit(0);
}
if (fleetEntry) process.env.SEMIO_REPO_BINARY = fleetEntry.path;
process.exitCode = await runStageCliV1(process.cwd(), [
  "cargo",stage,"--store=shared","--configuration=prototype","--",
  ...cargoArgs,
], {...process.env,SEMIO_OFFLOAD:"never"});
