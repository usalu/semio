import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { receiveScriptProcessInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { builtPluginModulesRootIn, nextActivationReceipt, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { serveInstanceLayoutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";
import { seedOwnedServeInstanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { activationComponentDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { qualifiedSharedDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚀️activation-vite-plugin/🛡️extension-route/🔖️support.ts";
import { runtimeCatalogBuildInventoryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { moduleDirectoryName } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";

const workspace = resolve(process.env.SEMIO_WORKSPACE_ROOT!);
const pluginId = "flow-extension-math";
const variant = "generation3d", profile = "prototype";
const reject = process.argv.includes("--reject");
const output = join(import.meta.dir, "🗑️generated");
mkdirSync(output, { recursive: true });

await receiveScriptProcessInvocation(process.env, async invocation => {
  const temp = mkdtempSync(join(output, "seed-own-"));
  try {
    const base = serveInstanceLayoutV1(workspace, "procedural3d-seed-check", variant, profile);
    const layout = { ...base, root: temp, modules: join(temp, "m"), extensions: join(temp, "e"), activation: join(temp, "a") };
    const products = repositoryCachePartitionRootDataV1(workspace, "products");
    const font = join(frameworkOsViteArtifactPathsV1(products, profile).fonts, FONT_ASSET);
    const modules = builtPluginModulesRootIn(workspace, profile);
    const directory = moduleDirectoryName(pluginId, runtimeCatalogBuildInventoryV1().moduleDirectories);
    const bytestamp = await activationComponentDigestV1(join(modules, directory), invocation.control.signal);
    const qualified = await qualifiedSharedDigestV1(modules, font, bytestamp);
    const good = nextActivationReceipt(variant, profile, [{ pluginId, artifactSha256: qualified }]);
    const staged = await seedOwnedServeInstanceV1(workspace, invocation, layout, good, invocation.control.signal);
    if (staged.length !== 1 || !staged[0].changed || staged[0].artifactSha256 !== bytestamp) throw Error("Real retained-font seed did not stage the selected module");
    if (!reject) {
      console.log(JSON.stringify({ kind: "owned-react-seed-check", pluginId, acceptedExact: true }));
      return;
    }
    const before = readActivationReceipt(layout.activation);
    const changed = createHash("sha256").update(qualified).digest("hex");
    const bad = nextActivationReceipt(variant, profile, [{ pluginId, artifactSha256: changed }]);
    try {
      await seedOwnedServeInstanceV1(workspace, invocation, layout, bad, invocation.control.signal);
      throw Error("Changed receipt passed");
    } catch (error) {
      if (!(error instanceof Error) || error.message !== `Activation artifact differs: ${pluginId}`) throw error;
      const after = readActivationReceipt(layout.activation);
      if (JSON.stringify(before) !== JSON.stringify(after) || await activationComponentDigestV1(join(layout.modules, directory),invocation.control.signal) !== bytestamp) throw Error("Rejected seed changed the private activated module");
      console.log(JSON.stringify({ kind: "owned-react-seed-check", pluginId, refusedChanged: true, preservedDestination: true }));
      throw error;
    }
  } finally { rmSync(temp, { recursive: true, force: true }); }
});
