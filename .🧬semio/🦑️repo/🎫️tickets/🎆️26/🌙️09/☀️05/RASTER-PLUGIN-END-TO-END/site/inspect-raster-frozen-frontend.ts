/** 🧊️ Checks the exact renderer overlay the managed Raster Vite build will use. */
import { join } from "node:path";
import { requireCheckoutSnapshotRootV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { createNativeBuildCallerCapabilitiesV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { withFrozenReleaseSourceLaneV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import { withFrozenBrowserFrontendV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🌐️frontend/🟦️.ts";
import { linkDistributionEntry } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "@semio-tech/process/routing";

const [frontendRoot, componentDigest] = process.argv.slice(2);
if (!frontendRoot || !componentDigest || !/^[a-f0-9]{64}$/u.test(componentDigest)) throw Error("Exact frontend root and component provenance required");
const workspace = process.cwd(), frontend = await requireCheckoutSnapshotRootV1(frontendRoot, workspace);
const args = ["dev", "browser-site", "raster", "release", "--component-source=" + componentDigest, "--frontend-source=" + frontend.digest];
const capabilities = createNativeBuildCallerCapabilitiesV1(workspace, args, "semio", { SEMIO_BUILD_MODE: "release" });
const owner = "test:raster-frozen-linkage";
await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner, maximumElapsedMilliseconds: 600000 }, capabilities, Date.now()), async invocation => {
  const phase = createIssuedResourceControlV1(invocation, owner, 0);
  await withFrozenReleaseSourceLaneV1(workspace, { root: frontendRoot, digest: frontend.digest }, invocation, phase, lane =>
    withFrozenBrowserFrontendV1(workspace, invocation, phase, lane, async root => {
      const result = await linkDistributionEntry({
        workspace: root,
        entry: join(root, "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🚀️entry/🟦️.ts"),
        rendererRoot: join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"),
        renderer: "react",
      });
      console.log(JSON.stringify({ frontend: frontend.digest, ...result }, null, 2));
      if (result.problems.length) throw Error("Frozen Raster frontend has unresolved imports");
    }));
});
