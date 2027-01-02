import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import fixture from "./bim-wgpu-published-module-fixture.json";

test("WGPU page hands an immutable absolute module URL to worker selection", async () => {
  const root = process.cwd();
  const bootPath = root + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️renderer-boot/🟦️.ts";
  expect(readFileSync(bootPath, "utf8")).toContain("moduleUrl: publishedModuleUrl(moduleUrl)");
  const assets = await import(pathToFileURL(root + "/🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts").href);
  const selection = await import(pathToFileURL(root + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️renderer-boot/🧩️selection/🟦️.ts").href);
  const scope = globalThis as any, before = { location: scope.location, document: scope.document };
  try {
    scope.location = { origin: new URL(fixture.page).origin };
    scope.document = { baseURI: fixture.page, querySelector: (selector: string) => selector.includes("semio-runtime-base") ? { getAttribute: () => fixture.runtimeBase } : selector.includes("semio-runtime-assets") ? { getAttribute: () => JSON.stringify(fixture.assetRoutes) } : null };
    const routed = assets.publishedModuleUrl(new URL(fixture.module).href);
    const boot = selection.resolveEmbeddedWgpuBoot({ modules: [{ pluginId: "column", moduleUrl: routed }], baseUrl: fixture.page });
    expect(boot.plugins[0].moduleUrl).toBe(new URL(fixture.expected).href);
  } finally { scope.location = before.location; scope.document = before.document; }
});
