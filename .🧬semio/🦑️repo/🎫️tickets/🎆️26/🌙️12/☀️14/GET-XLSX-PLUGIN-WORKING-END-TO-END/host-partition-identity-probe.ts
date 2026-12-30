/** 🔐 Checks that the release planner and host endpoint agree on a real retained partition row. */
import assert from "node:assert/strict";
import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {partitionGroupDigestV1, partitionGroupV1, withPartitionStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {ownedPinEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🪪️pin-scope/🟦️.ts";
import {sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import {repositoryCommandKernelKeyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🔑️key/🟦️.ts";
import {hostImplementationV1, settledHostImplementationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts";
import {hostReloadIdentityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🔄️reload/🟦️.ts";
import {hostEndpointsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(generated, {recursive: true});
const root = mkdtempSync(join(generated, "host-pin-"));
try {
  mkdirSync(join(root, ".🧬semio"));
  const kernel = repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧰️utility/🟦️.ts", import.meta.url)));
  const pointer = (entry: string, value: string) => ({
    version: 1 as const, entry, digest: value.repeat(64), loader: "d".repeat(64), bytes: 1, files: 1, promotedAtMs: 1, previous: []
  });
  const door = pointer("door", "a");
  const group = partitionGroupV1(door, [pointer(kernel, "b")]);
  const implementation = partitionGroupDigestV1(group);
  const token = "12345678-1234-1234-1234-123456789abc";
  withPartitionStoreV1(root, sealedPolicyV1, db => db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)", token, process.pid, JSON.stringify(group)));
  const environment = ownedPinEnvironmentV1({
    XDG_RUNTIME_DIR: "/tmp",
    SEMIO_SEALED_PARTITION_PIN: token,
    SEMIO_SEALED_PARTITION_ROOT: root,
    SEMIO_SEALED_PARTITION_DIGEST: implementation,
    SEMIO_SEALED_DOOR_DIGEST: door.digest
  });
  assert.equal(hostImplementationV1(root, environment), implementation);
  assert.equal(await settledHostImplementationV1(root, environment, implementation), implementation);
  assert.deepEqual(await hostReloadIdentityV1(root, environment, implementation)(), {implementation});
  assert.equal(hostEndpointsV1(implementation, environment, process.platform, "law", root).identity.implementation, implementation);
  assert.throws(() => hostEndpointsV1(door.digest, environment, process.platform, "law", root), /implementation digest disagrees/);
  assert.throws(() => hostImplementationV1(root, {...environment, SEMIO_SEALED_DOOR_DIGEST: "9".repeat(64)}), /door digest disagrees/);
  assert.throws(() => hostImplementationV1(root, {...environment, SEMIO_SEALED_PARTITION_PIN: "12345678-1234-1234-1234-123456789abd"}), /pin is unavailable/);
  console.log("The planner and endpoint accepted one owned group and refused a wrong door, wrong host identity and missing pin");
} finally {
  rmSync(root, {recursive: true});
}
