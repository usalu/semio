/** 🛂️ The steps the site needs after the link of a component, without a cargo pass: the published descriptor emitter describes the linked bytes (which the component
 * build stages unchanged), the tool's own strict reader checks the pair, and the component, the pair and their hashes are kept together.
 * usage: repo capacity run --memory=<MB> -- <bun> <this file> <linked component.wasm> <out folder> [<folder with the known pair, to compare byte for byte>]
 * ENERGY_PAIR=<folder> takes a pair already described from this component instead of describing again. */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const repo = resolve(import.meta.dirname, "../../../../../../../.."), [wasm, out, known] = process.argv.slice(2).map(path => resolve(path));
if (!wasm || !out) throw Error("usage: <linked component.wasm> <out folder> [<known pair folder>]");
const emitter = join(process.env.ENERGY_TOOLS ?? join(repo, ".cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin"), "semio-plugin-describe"), pair = ["🔣️.json", "🛂️.descriptor.semio"] as const;
const tree = process.env.ENERGY_TREE ?? join(process.env.HOME!, ".l/3f08/c/384936793c20");
/** 🌳️ The reader of the component's own sealed tree, whose app channel it speaks; live may be a channel ahead. */
const {verifySemanticDescriptorPairBytesV1} = await import(join(tree, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const sha256 = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
const bytes = readFileSync(wasm);
if (bytes.subarray(0, 4).toString("latin1") !== "\0asm") throw Error("not a WebAssembly binary: " + wasm);
const staging = join(out, ".describe");
rmSync(staging, {recursive: true, force: true});
mkdirSync(staging, {recursive: true});
const described = process.env.ENERGY_PAIR;
if (described) for (const name of pair) copyFileSync(join(described, name), join(staging, name));
else {
  const run = spawnSync(emitter, ["describe", wasm, "--out", staging, "--prepare-actor"], {stdio: "inherit"});
  if (run.status !== 0) throw Error(`the descriptor emitter ended with ${run.status ?? run.signal}`);
}
verifySemanticDescriptorPairBytesV1(readFileSync(join(staging, pair[0])), readFileSync(join(staging, pair[1])));
for (const name of readdirSync(staging)) copyFileSync(join(staging, name), join(out, name));
rmSync(staging, {recursive: true, force: true});
const component = join(out, wasm.split("/").pop()!);
if (component !== wasm) copyFileSync(wasm, component);
const rows = [component, ...pair.map(name => join(out, name))].map(path => ({file: path.slice(out.length + 1), bytes: readFileSync(path).length, sha256: sha256(path)}));
writeFileSync(join(out, "hashes.json"), JSON.stringify(rows, null, 2) + "\n");
for (const row of rows) console.log(`[finish] ${row.file} ${row.bytes} ${row.sha256}`);
if (known) {
  const different = pair.filter(name => !readFileSync(join(known, name)).equals(readFileSync(join(out, name))));
  console.log(different.length ? `[finish] DIFFERS from the known pair: ${different.join(", ")}` : "[finish] equals the known pair byte for byte");
  if (different.length) process.exit(1);
}
