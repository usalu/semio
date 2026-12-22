import { readFile, realpath } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const [workspace, store, ...scopes] = process.argv.slice(2);
if (!isAbsolute(workspace) || !isAbsolute(store) || !scopes.length) throw Error("Absolute workspace, dependency store and scopes required");

const rows = [];
for (const scope of scopes) {
  const endpoint = resolve(workspace, scope, "node_modules");
  const target = await realpath(endpoint);
  const local = relative(store, target).split(/[/\\]/u);
  if (local.length !== 3 || local[0] !== "j" || !/^[0-9a-f]{20}$/u.test(local[1]) || local[2] !== "node_modules") {
    throw Error(`The ${scope} root endpoint does not belong to the selected store`);
  }
  const receipt = JSON.parse(await readFile(join(dirname(target), "bindings.json"), "utf8"));
  if (receipt.version !== 4 || receipt.purpose !== "current-dependency-source-owner-ready" || receipt.scope !== scope || !/^[0-9a-f]{64}$/u.test(receipt.generation) || !receipt.generation.startsWith(local[1])) {
    throw Error(`The ${scope} owner receipt does not describe the selected generation`);
  }
  const neutral = join(store, "consumer", "neutral");
  const expected = new Map(receipt.bindings.map(row => {
    const child = relative(neutral, row.sourceDirectory);
    if (!child || isAbsolute(child) || child.split(/[/\\]/u).includes("..")) throw Error(`The ${scope} receipt has a foreign source declaration`);
    return [join(workspace, child), row.targetDirectory];
  }));
  if (expected.size !== receipt.bindings.length || expected.get(endpoint) !== target) throw Error(`Incomplete ${scope} binding declaration`);
  for (const [source, candidate] of expected) {
    const sourcePath = relative(workspace, source).split(/[/\\]/u);
    const stagePath = relative(dirname(target), candidate).split(/[/\\]/u);
    if (sourcePath.includes("..") || isAbsolute(relative(workspace, source)) || sourcePath.at(-1) !== "node_modules"
      || stagePath.includes("..") || isAbsolute(relative(dirname(target), candidate)) || stagePath.at(-1) !== "node_modules"
      || await realpath(source) !== candidate) throw Error(`Recorded ${scope} checkout binding differs: ${source}`);
  }
  rows.push({ scope, generation: receipt.generation, members: receipt.members.length, verifiedBindings: expected.size });
}
console.log(JSON.stringify({ workspace, store, rows }));
