import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import nativeCatalog from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json";
import { PLAYGROUND_BUILD_TARGETS } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts";
import { composeSpecificOsCatalogV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts";
import { readNativeCatalogV1 } from "@semio-tech/plugin-registry/runtime";
import { semioAssetsVitePlugin } from "@semio-tech/ui-styling/builder/vite/assets";
import { ACTIVATION_RECEIPT_FILE, developmentRuntimeRoot } from "@semio-tech/framework-os-dev/activation";
import { semioBackboneVitePlugin } from "@semio-tech/framework-os-dev/vite-plugins/backbone-vite-plugin";
import { createWgpuBrowserConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🟦️.ts";
import { wgpuCompletedFrameworkRootsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎚️config/🟦️.ts";
import { renderBrowserBoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⚙️browser-build/🟦️.ts";

const completed = wgpuCompletedFrameworkRootsV1("prototype");
const scratch = join(import.meta.dir, "🗑️generated");
const wgpu = resolve(completed.bootRoot, "../..");
const bootRoot = join(scratch, "wgpu-browser-boot");
const libraryRoot = join(scratch, "wgpu-renderer-boot");

if (import.meta.main) {
  const bundleRoot = join(wgpu, "📦️packages", "🟦️typescript");
  for (const [entry, directory] of [["browser-boot", bootRoot], ["renderer-boot", libraryRoot]] as const) {
    const artifact = await renderBrowserBoot(bundleRoot, completed.workspace, entry);
    await mkdir(directory, { recursive: true });
    await writeFile(join(directory, "🟨️.js"), artifact.content);
  }
}

export default () => {
  const variant = process.env.SEMIO_PLUGIN;
  const port = Number(process.env.S_OS_PORT);
  const playground = PLAYGROUND_BUILD_TARGETS.find(row => row.variant === variant);
  if (!playground || !["fem2d", "fem3d"].includes(playground.variant) || !Number.isInteger(port) || port < 1 || port > 65535) throw new Error("Select the FEM variant and a loopback port");
  const catalog = composeSpecificOsCatalogV1(`http://127.0.0.1:${port}/`, {
    maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536,
    deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {},
  }).rows;
  const activation = developmentRuntimeRoot(completed.workspace, playground.variant, "prototype", "react");
  const config = createWgpuBrowserConfig({
    ...completed, root: join(wgpu, "🌐️server"), variant: playground.variant, catalog,
    nativeCatalog: readNativeCatalogV1(nativeCatalog),
    compilerRoot: join(scratch, "wgpu"), bootRoot, libraryRoot,
    extensionRoot: join(activation, "extensions"), reloadFile: join(activation, "activation", ACTIVATION_RECEIPT_FILE),
    assets: playground.assets, assetServeMode: "fetch",
  });
  return { ...config, plugins: [...config.plugins!, semioBackboneVitePlugin(), ...semioAssetsVitePlugin(completed.workspace)] };
};
