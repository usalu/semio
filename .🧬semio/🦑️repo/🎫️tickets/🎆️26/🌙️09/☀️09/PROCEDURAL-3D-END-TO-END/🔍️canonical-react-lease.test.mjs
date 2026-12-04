import { test } from "bun:test";
import assert from "node:assert/strict";
import { canonicalReactInput, canonicalReactOrigin, canonicalInstalledBytes } from "./🔍️canonical-react-lease.mjs";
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
