import { test } from "bun:test";
import assert from "node:assert/strict";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./🔍️canonical-react-fixture.json" with { type: "json" };
import { canonicalReactInput, canonicalReactOrigin, canonicalInstalledBytes, recordedReactCuts } from "./🔍️canonical-react-lease.mjs";
import { serveInstanceLayoutV1, serveInstanceRootsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";

test("explicit owner, fresh log and source-cut identify one repository instance", () => {
  const env = { SEMIO_PROBE_OWNER: "agent-1", SEMIO_PROBE_SERVE_LOG: "/tmp/current.log", SEMIO_PROBE_SERVE_AFTER: "100", SEMIO_PROBE_SOURCE_CUT: "a".repeat(64) };
  const input = canonicalReactInput(env);
  assert.equal(input.owner, "agent-1");
  assert.throws(() => canonicalReactInput({...env, SEMIO_PROBE_SOURCE_CUT: ""}));
  assert.throws(() => canonicalReactInput({...env, SEMIO_PROBE_SERVE_LOG: "relative.log"}));
  assert.throws(() => canonicalReactInput({...env, SEMIO_PROBE_SERVE_AFTER: "0"}));
  const cut = {version:1,sourceDigest:input.cut};
  const cutLayout = serveInstanceLayoutV1(process.cwd(), input.owner, "generation3d", "prototype", cut);
  const liveLayout = serveInstanceLayoutV1(process.cwd(), input.owner, "generation3d", "prototype");
  assert.notEqual(cutLayout.root, liveLayout.root);
  assert.throws(() => serveInstanceRootsV1(process.cwd(), "prototype", {SEMIO_DEV_SERVE_INSTANCE_ROOT:cutLayout.root}));
  assert.equal(serveInstanceRootsV1(process.cwd(), "prototype", {SEMIO_DEV_SERVE_INSTANCE_ROOT:cutLayout.root}, cut).moduleRoot, cutLayout.modules);
  assert.equal(canonicalReactOrigin({origin:"http://0.0.0.0:38214"}), "http://127.0.0.1:38214");
});


test("installed JavaScript uses the canonical preview2 rewrite", () => {
  const raw = Buffer.from('import { x } from "@bytecodealliance/preview2-shim/io";');
  const installed = canonicalInstalledBytes("component.js", raw);
  assert.notDeepEqual(installed, raw);
  assert.match(installed.toString(), /preview2-shim.*io\.js/);
  const wasm = Buffer.from([0, 97, 115, 109]);
  assert.deepEqual(canonicalInstalledBytes("component.wasm", wasm), wasm);
});


test("source-cut candidates are genuine log shapes ordered by latest occurrence", () => {
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE capture (position INTEGER, digest TEXT, admitted INTEGER)");
    const log = fixture.cutObservations.map((observation, index) => {
      const digest = observation.prefix.repeat(64);
      const short = observation.location === "wrong-directory" ? "unrelated" : digest.slice(0, 12);
      const directory = observation.location === "relative" ? join("relative", short) : join(process.cwd(), ".cache", "s", short);
      oracle.run("INSERT INTO capture VALUES (?, ?, ?)", [index, digest, Number(observation.accepted)]);
      return `[snapshot] source root ${directory} digest ${digest}`;
    }).join("\n");
    const expected = oracle.query("SELECT digest FROM capture WHERE admitted = 1 GROUP BY digest ORDER BY max(position) DESC").all();
    assert.deepEqual(recordedReactCuts(log), expected.map(row => row.digest));
  } finally { oracle.close(); }
});
