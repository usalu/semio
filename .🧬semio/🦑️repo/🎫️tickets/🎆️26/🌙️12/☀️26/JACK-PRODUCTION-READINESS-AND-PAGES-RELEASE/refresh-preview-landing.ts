import assert from "node:assert/strict";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const [from = "jl", into = "jm", mode = "--refresh-outer-locks"] = process.argv.slice(2);
assert.match(from, /^j[a-z]$/u);
assert.match(into, /^j[a-z]$/u);
assert.notEqual(from, into);
assert.ok(["--refresh-outer-locks", "--keep-locks"].includes(mode));
const previous = join(generated, from);
const result = join(generated, into);
const plan = await Bun.file(join(previous, "stage.json")).json();
assert.equal(plan.id, from);
assert.deepEqual(plan.deletes, []);
const excluded = new Set(mode === "--keep-locks" ? [] : ["🧰️framework/Cargo.lock",
  "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock"]);
const hash = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
for (const lock of excluded) assert.match(plan.bases[lock], /^[0-9a-f]{64}$/u);
const bases = new Map<string, Uint8Array>();
const changes = new Map<string, Uint8Array>();
async function visit(folder: string) {
  for (const entry of await readdir(folder, { withFileTypes: true })) {
    const archive = join(folder, entry.name);
    if (entry.isDirectory()) {
      await visit(archive);
      continue;
    }
    assert.ok(entry.isFile());
    const path = relative(join(previous, "tree"), archive);
    if (excluded.has(path)) continue;
    const candidate = await readFile(archive);
    const live = Bun.file(path);
    if (await live.exists()) {
      const base = await live.bytes();
      const baseHash = hash(base);
      if (baseHash === hash(candidate)) {
        delete plan.bases[path];
        continue;
      }
      assert.equal(baseHash, plan.bases[path], `Concurrent source edit: ${path}`);
      bases.set(baseHash, base);
    } else assert.equal(plan.bases[path], undefined, path);
    assert.ok(join(result, "tree", path).length <= 256, path);
    changes.set(path, candidate);
  }
}
await visit(join(previous, "tree"));
for (const lock of excluded) delete plan.bases[lock];
assert.ok(Object.keys(plan.bases).every(path => changes.has(path)));
await mkdir(result);
await mkdir(join(result, "base"));
for (const [digest, bytes] of bases) await writeFile(join(result, "base", digest), bytes, { flag: "wx" });
for (const [path, bytes] of changes) {
  const file = join(result, "tree", path);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, bytes, { flag: "wx" });
}
await writeFile(join(result, "stage.json"), JSON.stringify({ ...plan, id: into }, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify({ result, staged: changes.size, regenerating: [...excluded] }));
