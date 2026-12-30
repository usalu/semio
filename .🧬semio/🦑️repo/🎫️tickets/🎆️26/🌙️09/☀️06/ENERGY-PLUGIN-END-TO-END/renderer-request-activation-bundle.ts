/** 🧶️ Checks the live renderer import seam with a verified peer module supplied in memory. */
import {strict as assert} from "node:assert";
import {dirname, resolve} from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const peers = ["g1-server", "g1-m01"];
const receipts = await Promise.all(peers.map(peer => Bun.file(resolve(import.meta.dir, "🗑️generated", `request-activation-${peer}.json`)).json()));
const owner = receipts[0].result.rows.find((row: {path: string}) => row.path.endsWith("/🧵️request-activation/🟦️.ts"));
assert.ok(owner?.base64);
const bytes = Buffer.from(owner.base64, "base64");
const digest = new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
for (const [index, receipt] of receipts.entries()) {
  const row = receipt.result.rows.find((entry: {path: string}) => entry.path === owner.path);
  assert.equal(receipt.target, peers[index]);
  assert.equal(row.sha256, digest);
  assert.equal(row.bytes, bytes.length);
  assert.ok(bytes.equals(Buffer.from(row.base64, "base64")));
}

const path = resolve(root, owner.path);
const consumers = receipts[0].result.rows.filter((row: {path: string}) => /\/(🪢️handle-scope|📞️extension-and-request-actors)\/🟦️\.ts$/u.test(row.path));
assert.equal(consumers.length, 2);
const entrypoints = consumers.map((row: {path: string}) => resolve(root, row.path));
for (const overlay of [false, true]) {
  const links = new Set<string>();
  const result = await Bun.build({entrypoints, target: "browser", write: false, throw: false, plugins: [{name: "request-activation-seam", setup(build) {
    build.onResolve({filter: /.*/}, args => {
      if (!args.importer) return;
      if (args.path.endsWith("/🧵️request-activation/🟦️.ts")) {
        assert.equal(resolve(dirname(args.importer), args.path), path);
        links.add(args.importer);
        return overlay ? {path, namespace: "peer-activation"} : {path};
      }
      return {path: args.path, external: true};
    });
    build.onLoad({filter: /.*/, namespace: "peer-activation"}, () => ({contents: bytes.toString("utf8"), loader: "ts"}));
  }}]});
  console.log(JSON.stringify({overlay, success: result.success, imports: links.size, diagnostics: result.logs.map(entry => entry.message)}));
  assert.equal(links.size, 2);
  if (overlay) assert.ok(result.success);
}
