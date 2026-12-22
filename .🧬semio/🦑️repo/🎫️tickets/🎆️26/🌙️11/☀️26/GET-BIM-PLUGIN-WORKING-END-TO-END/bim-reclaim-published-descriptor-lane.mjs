import assert from "node:assert/strict";
import { readFileSync, statfsSync, statSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { removeIdleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";

const image = "/Users/ueli/.l/3f08/x/p-16c1dec9";
const mount = join(image, "m");
const root = join(mount, "u");
const id = "q6e1abb";
const lane = join(root, "l", id);
const emitter = ".cache/b/p/m/ep/darwin/8deeb7f2591ee301e78cee37d31200d4360473385bcba1b0d3ffd2f83c5bcad3";
const pin = "3dd583ac9c54395b36f88f8e296a83bd8a3888fffdc92db237cd663ba46bb0ff:c9dd53463e4f4fbbdc88fb8193c7d11c30f729767ad8e387b90388cbf415cfa7:ee15c7bc50f0540de57826f439fcd13a3b1d48b0e87919bbc395abb6f38fef8d";
const bytesAvailable = () => {
  const capacity = statfsSync(mount, { bigint: true });
  return capacity.bavail * capacity.bsize;
};
const before = bytesAvailable();
assert.notEqual(statSync(mount).dev, statSync(image).dev);
assert.notEqual(statSync(emitter).dev, statSync(mount).dev);
assert.equal(statSync(lane).dev, statSync(mount).dev);
assert.ok(before < 5280013037n, "The compiler image no longer needs this reclamation");
const digest = file => createHash("sha256").update(readFileSync(join(emitter, file))).digest("hex");
const verifyEmitter = () => assert.equal(
  ["semio-plugin-describe", "compilation/receipt.json", "compilation/index.json"].map(digest).join(":"),
  pin,
);
verifyEmitter();
const proof = JSON.parse(readFileSync(join(emitter, "compilation/receipt.json"), "utf8"));
assert.equal(proof.cwd, "/Users/ueli/.l/3f08/c/f23dd7c8314c");
assert.equal(proof.status, 0);
assert.equal(proof.cancelled, false);
const meta = JSON.parse(readFileSync(join(lane, "lane.json"), "utf8"));
assert.equal(meta.id, id);
assert.equal(meta.agent, "01a29125-0918-75d0-a2ca-be74be3d35ce");
assert.equal(meta.session, "a3fba9d52db0.a23vyxfzmgf");
assert.equal(meta.crateKey, "e72cef77a321");
assert.deepEqual(meta.crates, ["semio-plugin-describe"]);
const removed = removeIdleLaneV1(root, id, Date.now(), (kind, facts) => console.log({ kind, facts }), error => console.error(error));
verifyEmitter();
console.log({ removed, beforeBytes: String(before), afterBytes: String(bytesAvailable()) });
if (!removed) process.exitCode = 3;
