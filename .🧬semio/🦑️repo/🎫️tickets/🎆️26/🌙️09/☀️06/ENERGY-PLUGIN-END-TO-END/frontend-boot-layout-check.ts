import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, resolve } from "node:path";

const root = process.cwd();
const receipt = (run: string) => JSON.parse(readFileSync(resolve(root, ".cache/f/runs", run, "output.log"), "utf8").split("\n").find(line => line.startsWith('{"ok"'))!);
const a = receipt("20261230T054136635Z-52965-ozd7x8"), b = receipt("20261230T054144122Z-53311-umg901");
assert.equal(a.target, "g1-server"); assert.equal(b.target, "g1-m01");
for (const row of a.result.rows) {
  const peer = b.result.rows.find((other: { path: string }) => other.path === row.path);
  assert(peer); const bytes = Buffer.from(row.base64, "base64");
  assert.equal(bytes.length, row.bytes); assert.equal(createHash("sha256").update(bytes).digest("hex"), row.sha256);
  assert.equal(peer.sha256, row.sha256); assert(bytes.equals(Buffer.from(peer.base64, "base64")));
}
const layout = a.result.rows[0], target = resolve(root, layout.path), contents = Buffer.from(layout.base64, "base64").toString("utf8");
const dir = dirname(dirname(target));
const entry = resolve(dir, "🚪️install/🟦️.ts");
for (const overlay of [false, true]) {
  const seen = new Set<string>();
  const result = await Bun.build({ entrypoints: [entry], target: "browser", write: false, throw: false, plugins: [{ name: "exact-peer-layout", setup(build) {
    build.onResolve({ filter: /📐️layout/ }, args => {
      const path = resolve(dirname(args.importer), args.path);
      if (path !== target) return;
      seen.add(args.importer);
      if (overlay) return { path, namespace: "peer-layout" };
    });
    build.onLoad({ filter: /.*/, namespace: "peer-layout" }, () => ({ contents, loader: "ts", resolveDir: dirname(target) }));
  } }] });
  console.log(JSON.stringify({ overlay, success: result.success, imports: seen.size, errors: result.logs.map(String) }));
  assert.equal(result.success, overlay); assert.equal(seen.size, 3);
}
