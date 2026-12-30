import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";

const [option, revision, ...extra] = process.argv.slice(2);
assert(extra.length === 0 && (revision === undefined || revision === "--reconciled"));
assert(option === undefined || option === "--native-landing" || option === "--verify-live" || option === "--prepare-reconciled");
const reconciled = option === "--prepare-reconciled" || revision === "--reconciled";
const main = reconciled ? "mu" : "me";
const gate = reconciled ? {stage:"mw",run:"20261229T130736985Z-97481-zl0daq",manifest:"f599dc53b2108a6078f0984062b4ddb4f366198ed74289055b5e87874d8f7639"}
  : {stage:"mn",run:"20261229T123227827Z-91619-ly7qb1",manifest:"0fc151797ff36e37509396f17c64c38f79c7134de9fd8b4c5cb2f2445924980f"};
const root = process.cwd();
const generated = join(import.meta.dirname, "🗑️generated");
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const stages = new Map([
  [main, main === "mu" ? "9d03be3a091db9351abab6ac3b39a57f116cb7de44eade161399e611e3a77685" : "0c6b19b70e034d0cab91bfeac02725708d50a6355060156e8a0ade829680866e"],
  ["mf", "2fe54269657ad2df30af63cc89e44736fcd2d5977dba9a6f723fac408d8ca862"],
  ["mk", "b92255dc6bdd74c8312d733cecef3db0220a8372245cbdd9007ccf318482a5c7"],
  ["mm", "3441bfc6d968f02be01dd2e92d87ae8c65186e422abccda113f1704a6f9e87f1"],
]);
const dev = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/";
const replacements = new Map([
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts", ["47a0ce6fba3b8922fda6ed043fdddd962eb0a00e49eed70d8a6ed4b7be699ae0", "f8f1d443b8e6488e690e56a7ae3b17e3a6c28370e75f7b44a8d514804fa898d2"]],
  [dev+"🌐️site/🟦️.ts", ["1506dedbd8cadb59e44a6abf7ffa303145bb55469c12ca7f949bbea3648745a8", "9956ba0e0173e0f07bf11d0c597fddf50794acfc49d57b1f21f8c8e0a2390c49"]],
  [dev+"🌐️browser-site/🟦️.ts", ["78c72b36a39afc09c5ed38247ad3e6b9a1beb7bc2ea361b222fb65b283a550d2", "00b5cbb26f32bfb980f7b9cad8ff4dfe2890b03469df089a8eaba19dee8f3fe9"]],
  ["✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts", ["70f40f8e4594bbca5a36b54028234d8445399ab06fae59ab8b0d40768414e838", "d91b67369193ce58d247dc425d05ab205c92cc28918aea91627614802d20fc68"]],
]);
type Input = { id: string; base: string | null; bytes: Buffer | null; sha: string | null };
const changes = new Map<string, Input[]>();
const source = new Map<string, string>();
const overlaps = new Set<string>();
const current = new Map<string, Buffer | null>();
async function physical(path: string) {
  try {
    assert((await lstat(path)).isFile(), path);
    return await readFile(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}
function record(path: string, value: Input) {
  const prior = changes.get(path);
  if (!prior) changes.set(path, [value]);
  else {
    assert(value.id === "mf" && prior.length === 1 && prior[0]!.id === main);
    assert.equal(value.base, prior[0]!.base, path);
    assert.deepEqual([prior[0]!.sha, value.sha], replacements.get(path), path);
    overlaps.add(path);
    prior.push(value);
  }
}

for (const [id, pin] of stages) {
  const stage = join(generated, id), tree = join(stage, "tree"), manifest = join(stage, "stage.json");
  const encoded = await readFile(manifest);
  assert.equal(digest(encoded), pin, id);
  source.set(manifest, pin);
  const meta = JSON.parse(encoded.toString("utf8"));
  assert.equal(meta.version, 1);
  assert.equal(meta.id, id);
  const names = new Set<string>(meta.deletes);
  for (const entry of (await readdir(tree, {recursive:true, withFileTypes:true})).filter(row => !row.isDirectory())) {
    assert(entry.isFile());
    const location = join(entry.parentPath, entry.name);
    const path = relative(tree, location).split(sep).join("/");
    assert(!names.has(path), path);
    names.add(path);
    const bytes = await readFile(location), sha = digest(bytes);
    source.set(location, sha);
    record(path, {id, base:meta.bases[path] ?? null, bytes, sha});
  }
  for (const path of meta.deletes) record(path, {id, base:meta.bases[path] ?? null, bytes:null, sha:null});
  for (const path of Object.keys(meta.bases)) assert(names.has(path), path);
}
assert.equal(overlaps.size, replacements.size);
const same = (left: Buffer | null, right: Buffer | null) => left === null || right === null ? left === right : left.equals(right);
const pending = new Map<string, Buffer | null>();
for (const [path, versions] of changes) {
  const bytes = await physical(join(root, path)), sha = bytes && digest(bytes);
  const first = versions[0]!, last = versions.at(-1)!;
  assert(sha === first.base || versions.some(version => sha === version.sha), "Live source drift: " + path);
  current.set(path, bytes);
  if (!same(bytes, last.bytes)) pending.set(path, last.bytes);
}
const verify = async () => {
  for (const [path, sha] of source) assert.equal(digest(await readFile(path)), sha, path);
  for (const [path, before] of current) assert(same(await physical(join(root, path)), before), path);
  if (reconciled) {
    const receipt = await readFile(join(generated,"mv-receipt.json"));
    assert.equal(digest(receipt),"48bff8c5962d93fd4ef206e344099b2783246fbc99e4465c44948f60d6e7a4c9");
    for (const [path, pin] of Object.entries<string>(JSON.parse(receipt.toString("utf8")).omittedLive)) {
      const bytes = await physical(join(root,path));
      assert(bytes && digest(bytes) === pin,path);
    }
  }
};
if (option === "--verify-live") {
  await verify();
  assert.equal(pending.size, 0, "The live checkout differs from the accepted native site inputs");
  if (reconciled) for (const [stage, pin] of [
    ["mp","91439b6b2d7514142548f8ea385e95be05c5a7872d600bbdbd661346f96672c4"],
    ["r","3b6f673c0b6a89e0ad2851e62a3266a3949ed04fa8514bf4b3b6390914bb4fda"],
  ]) {
    const tree = join(generated,stage!,"tree");
    const paths = (await readdir(tree,{recursive:true,withFileTypes:true})).filter(row=>!row.isDirectory()).map(row=>{
      assert(row.isFile());
      return relative(tree,join(row.parentPath,row.name)).split(sep).join("/");
    }).sort();
    const inventory = await Promise.all(paths.map(async path=>{
      const bytes = await readFile(join(tree,path));
      assert(same(bytes,await physical(join(root,path))),path);
      return [path,digest(bytes)];
    }));
    assert.equal(digest(Buffer.from(JSON.stringify(inventory))),pin,stage);
  }
  console.log("The live checkout matches the accepted native site inputs.");
  process.exit(0);
}
const id = option === "--native-landing" ? "mo" : option === "--prepare-reconciled" ? "mw" : "mn";
if (id === "mo") {
  const proofId = gate.run;
  const proof = JSON.parse(await readFile(join(root,".cache","f","runs",proofId,"run.json"),"utf8"));
  assert.equal(proof.id, proofId);
  assert.equal(proof.state, "finished");
  assert.equal(proof.exitCode, 0);
  const command = "repo tools exec --light bun -- " + join(relative(root,import.meta.dirname),"check-managed-release-stage.ts") + " " + gate.stage;
  assert.equal(proof.command,new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true}));
  assert.equal(digest(await readFile(join(generated,gate.stage,"stage.json"))),gate.manifest);
  assert(pending.size > 0, "The publication source already matches the live checkout");
  for (const [path, bytes] of pending) {
    const versions = changes.get(path)!;
    assert.equal(versions.at(-1)?.id, "mf", "An earlier source stage is not landed: " + path);
    if (versions.length === 2) assert(same(current.get(path)!,versions[0]!.bytes), "The managed base is not landed: " + path);
    if (bytes) assert(same(bytes,await physical(join(generated,gate.stage,"tree",path))), "Unexpected publication bytes: " + path);
  }
}
const output = join(generated, id);
const bases = Object.fromEntries([...pending.keys()].flatMap(path => {
  const bytes = current.get(path);
  return bytes ? [[path, digest(bytes)]] : [];
}));
const deletes = [...pending].filter(([, bytes]) => bytes === null).map(([path]) => path);
const files = [...pending].filter(([, bytes]) => bytes !== null);
const max = Math.max(...files.map(([path]) => join(output, "tree", path).length), join(output, "stage.json").length);
assert(max <= 256, "The combined stage exceeds the path limit");
await verify();
await mkdir(output);
try {
  const written = new Set<string>();
  for (const [path, sha] of Object.entries(bases)) {
    if (written.has(sha)) continue;
    const target = join(output, "base", sha);
    await mkdir(dirname(target), {recursive:true});
    await writeFile(target, current.get(path)!, {flag:"wx"});
    written.add(sha);
  }
  for (const [path, bytes] of files) {
    const target = join(output, "tree", path);
    await mkdir(dirname(target), {recursive:true});
    await writeFile(target, bytes!, {flag:"wx"});
    assert.equal(digest(await readFile(target)), digest(bytes!), path);
  }
  const manifest = JSON.stringify({version:1,id,lane:"agent",title:id === "mn" || id === "mw" ? "Verify Jack native publication and current source" : "Land the verified Jack native publication owner",bases,deletes}, null, 2) + "\n";
  await verify();
  await writeFile(join(output, "stage.json"), manifest, {flag:"wx"});
  console.log(JSON.stringify({stage:id,manifest:digest(Buffer.from(manifest)),writes:files.length,deletes:deletes.length,maximumPath:max}));
} catch (error) {
  await rm(output, {recursive:true, force:true});
  throw error;
}
