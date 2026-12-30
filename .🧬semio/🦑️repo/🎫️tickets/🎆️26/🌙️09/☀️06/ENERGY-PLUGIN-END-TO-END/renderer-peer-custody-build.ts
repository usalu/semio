/** 🧷️ Checks an exact peer custody capture against the local archive-lane entry without placing source files. */
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {extname, dirname, isAbsolute, relative, resolve, sep} from "node:path";

const workspace = process.cwd();
const args = process.argv.slice(2);
const testNames = new Map([
  ["--archive-test", "🛤️archive-lane"],
  ["--record-pages-test", "record-pages"],
  ["--custody-retirement-test", "custody-retirement"],
]);
const testName = testNames.get(args[0] ?? "");
const [origin, ...runs] = testName ? args.slice(1) : args;
assert.match(origin ?? "", /^g1-(?:server|m\d{2})$/u);
assert.ok(runs.length > 0);
const captured = new Map<string, Uint8Array>();
const inWorkspace = (path: string) => {
  if (!isAbsolute(path)) return false;
  const fromRoot = relative(workspace, path);
  return fromRoot !== "" && fromRoot !== ".." && !fromRoot.startsWith(`..${sep}`) && !isAbsolute(fromRoot);
};
for (const run of runs) {
  assert.match(run, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  const record = (await Bun.file(resolve(workspace, ".cache/f/runs", run, "output.log")).text()).split("\n").find(line => line.startsWith("{"));
  assert.ok(record, `Peer read was missing from ${run}`);
  const {ok, verb, target, result} = JSON.parse(record);
  assert.equal(ok, true);
  assert.equal(verb, "read");
  assert.equal(target, origin);
  for (const row of result.rows) {
    assert.ok(!row.error, `${row.path} ${row.error}`);
    const bytes = Buffer.from(row.base64, "base64");
    assert.equal(bytes.length, row.bytes);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), row.sha256);
    const path = resolve(workspace, row.path);
    assert.ok(inWorkspace(path) && row.path.split("/").includes("🌐️browser-store"));
    assert.ok(!captured.has(path));
    captured.set(path, bytes);
  }
}
const suffix = testName ? `🧪️tests/${testName}.test.ts` : "🛤️archive-lane/🟦️.ts";
const archiveEntry = [...captured.keys()].find(path => path.split(sep).join("/").endsWith(`/${suffix}`));
assert.ok(archiveEntry);
const seen = new Set<string>();
try {
  const result = await Bun.build({entrypoints: [archiveEntry], target: testName ? "bun" : "browser", format: "esm", ...(testName ? {external: ["ajv"]} : {}), plugins: [{
    name: "exact peer custody capture",
    setup(builder) {
      builder.onResolve({filter: /./u}, args => {
        const path = args.path.startsWith(".") ? resolve(dirname(args.importer), args.path) : isAbsolute(args.path) ? resolve(args.path) : args.path;
        if (captured.has(path)) return {path, namespace: "custody-capture"};
        if (args.namespace === "custody-capture" && inWorkspace(path)) return {path, namespace: "file"};
      });
      builder.onLoad({filter: /./u, namespace: "custody-capture"}, args => {
        const contents = captured.get(args.path);
        assert.ok(contents);
        seen.add(args.path);
        return {contents, loader: extname(args.path) === ".json" ? "json" : "ts"};
      });
    },
  }]});
  assert.ok(result.success, result.logs.join("\n"));
  const bundle = result.outputs[0];
  assert.ok(bundle);
  const test = testName ? resolve(import.meta.dirname, `🗑️generated/${testName}-peer.test.js`) : undefined;
  if (test) await Bun.write(test, bundle);
  console.log(JSON.stringify({origin, captured: captured.size, used: seen.size, bytes: bundle.size, test}));
} catch (error) {
  console.error(JSON.stringify({origin, captured: captured.size, used: seen.size}));
  throw error;
}
