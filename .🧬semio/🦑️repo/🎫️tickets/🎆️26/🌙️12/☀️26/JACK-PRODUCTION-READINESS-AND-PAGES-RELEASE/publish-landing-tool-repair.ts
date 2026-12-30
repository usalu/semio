import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile, writeFile} from "node:fs/promises";
import {join} from "node:path";

const root = process.cwd();
const ticket = import.meta.dirname;
const stage = join(ticket, "🗑️generated", "nm");
const sources = [
  ["20261229T145905494Z-37339-rgfd7f", "All six installed test overlay postimages match nm"],
  ["20261229T145911915Z-38456-aqw1if", "66 pass\n 0 fail\n 114 expect() calls"],
  ["20261229T144643755Z-17303-9ag6o8", "installed:typescript@5.9.3"],
] as const;
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
for (const [id, evidence] of sources) {
  const dir = join(root, ".cache", "f", "runs", id);
  const record = JSON.parse(await readFile(join(dir, "run.json"), "utf8"));
  assert.equal(record.id, id);
  assert.equal(record.state, "finished", id);
  assert.equal(record.exitCode, 0, id);
  assert((await readFile(join(dir, "output.log"), "utf8")).includes(evidence), id);
}
const manifest = await readFile(join(stage, "stage.json"));
assert.equal(digest(manifest), "a185a5cd75a7e284720d802860a3a0c845f493817080462e543ae963c0a42218");
const bases = JSON.parse(manifest.toString("utf8")).bases as Record<string, string>;
const postimages = [
  "e30675451b9788b8e023ab61ba5f61e89174934c7535ac225acf21ce3b8c510b",
  "b5a073f6dc9eee49481f9c53232e1febddd12ff55a2c5ec8799e2f89f1972c14",
  "7f7f52f8cbf3db6df512c031a176c928b8d8f6c2ad75a7c092cf25ec037f6f93",
  "a3ede6f6c764fcea41384e4b93c9f2ef572494d4ad5f45c8f166788ba052c649",
  "3bc9070fc980d33898c4c7c178fa68426fbac9e6d8ace4c410cde040b1453010",
  "3e127964c8fe85b4a006dd6589996bee340495f82d629d6266ba435308bd137c"
];
const changes = await Promise.all(Object.entries(bases).map(async ([path, base], index) => {
  const bytes = await readFile(join(stage, "tree", path));
  assert.equal(digest(bytes), postimages[index], path);
  return {path, base, bytes};
}));
assert.equal(changes.length, postimages.length);
async function verifyLive(expected: (change: typeof changes[number]) => string) {
  await Promise.all(changes.map(async change => {
    assert.equal(digest(await readFile(join(root, change.path))), expected(change), change.path);
  }));
}
async function repo(args: string[]) {
  const env = {...process.env};
  delete env.SEMIO_RUN_ID;
  delete env.SEMIO_RUN_DIRECTORY;
  const child = Bun.spawn(["repo", ...args], {cwd: root, env, stdin: "ignore", stdout: "inherit", stderr: "inherit"});
  assert.equal(await child.exited, 0, args.join(" "));
}
await verifyLive(change => change.base);
if (process.argv[2] === "--check") {
  assert.equal(process.argv.length, 3);
  console.log("The six exact tool repair postimages, live bases and focused test receipts matched.");
} else {
  assert.equal(process.argv.length, 2);
  await repo(["land", "change", "begin", ...changes.map(change => change.path)]);
  await verifyLive(change => change.base);
  for (const change of changes) await writeFile(join(root, change.path), change.bytes);
  await verifyLive(change => digest(change.bytes));
  await repo(["land", "change", "publish"]);
  await verifyLive(change => digest(change.bytes));
  console.log("Repo published all six exact landing tool repair postimages.");
}
