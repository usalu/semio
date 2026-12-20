import { strict as assert } from "node:assert";
import { join } from "node:path";
import { sourcingAcceptanceCutV1 } from "./sourcing-acceptance-source.ts";

const digest = process.argv[2];
assert.ok(process.argv.length === 3 && sourcingAcceptanceCutV1(digest));
const workspace = process.cwd();
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const hubRoot = "🌎️hub/🏗️bootstrap/🧾️provenance";
const { checkoutSnapshotBaseOfV1, checkoutSnapshotIdV1, withExistingCheckoutSnapshotV1 } = await import(join(workspace, processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } = await import(join(workspace, processRoot, "🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const { requireNativeBuildSchedulerCompatibilityV1 } = await import(join(workspace, processRoot, "📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"));
const { trustedBootstrapPreflightDescriptorsV1, trustedBootstrapSelectPackages } = await import(join(workspace, hubRoot, "🧭️bootstrap-selection/🟦️.ts"));
const { assertRetainedHubPreview2SourceV1 } = await import(join(workspace, hubRoot, "🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts"));

await receiveOrOpenScriptProcessInvocationV1(process.env, "probe:hub-source", async invocation => {
  const control = createIssuedResourceControlV1(invocation, "probe:hub-source", 60_000);
  const id = checkoutSnapshotIdV1(digest);
  const root = join(checkoutSnapshotBaseOfV1(workspace, id), id);
  return withExistingCheckoutSnapshotV1(workspace, root, control.signal, async snapshot => {
    assert.equal(snapshot.digest, digest);
    requireNativeBuildSchedulerCompatibilityV1({ cwd: snapshot.root, originCwd: workspace, schedulerFromPreparedCut: true, environment: { ...process.env, SEMIO_BUILD_MODE: "release" } });
    trustedBootstrapPreflightDescriptorsV1(snapshot.root, trustedBootstrapSelectPackages("stdio,stdio-text,gis,sourcing,space"));
    await assertRetainedHubPreview2SourceV1(snapshot.root, control);
    console.log(JSON.stringify({ digest, scheduler: "passed", descriptors: "passed", preview2: "passed" }));
  });
});
