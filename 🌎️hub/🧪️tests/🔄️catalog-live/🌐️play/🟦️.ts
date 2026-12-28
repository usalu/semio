import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { stat } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";
import scopeSchema from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧬️schema/🔣️.json" with { type: "json" };
import { loadPlaywrightV1, playwrightV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { chromiumProvisioned } from "../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { mountedCatalogGroupsV1 } from "./groups.ts";
import { managedPlayCommandV1, withManagedPlayV1 } from "./serve.ts";
import { proveMountedWgpuPluginGroupsV1 } from "./wgpu.ts";

type ModuleIndex = ReturnType<typeof validateTrustedPluginModuleIndexV1>;

/** 🌐️ Waits for the issued Play scope and admits only the exact active Hub generation. */
export async function readMountedWgpuCatalogV1(url: URL, hubOrigin: string, expected: ModuleIndex, signal: AbortSignal): Promise<ModuleIndex> {
  const deadline = AbortSignal.any([signal, AbortSignal.timeout(30_000)]);
  const read = async (path: string) => {
    const source = new URL(path, url.origin);
    for (;;) {
      const response = await fetch(source, { signal: deadline, redirect: "error", cache: "no-store" });
      if (response.status !== 503) {
        assert.equal(response.status, 200, "Play must expose the issued Hub scope and module index");
        return response.json();
      }
      await response.body?.cancel();
      await delay(250, undefined, { signal: deadline });
    }
  };
  const issuedPath = scopeSchema.$defs.Policy.const.endpoint;
  const scope = await read(issuedPath) as { hubOrigin?: unknown; pluginIds?: unknown; revision?: unknown } | null;
  assert(scope && typeof scope === "object", "Play must supply a scoped plugin roster");
  assert.equal(scope.hubOrigin, hubOrigin, "Play joined an unexpected Hub origin");
  assert(Array.isArray(scope.pluginIds) && scope.pluginIds.every((id: unknown) => typeof id === "string")
    && typeof scope.revision === "string" && /^[a-f0-9]{64}$/u.test(scope.revision), "Play must supply a scoped plugin roster and revision");
  const index = validateTrustedPluginModuleIndexV1(await read(SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1));
  assert.equal(index.generationId, expected.generationId, "Play joined an unexpected Hub generation");
  const authority = new Map(expected.modules.map(entry => [entry.pluginId, entry]));
  const issued = new Set(scope.pluginIds);
  for (const entry of index.modules) {
    assert(issued.has(entry.pluginId), "Play projected an unissued Hub module");
    assert.deepEqual(entry, authority.get(entry.pluginId), "Play projected an unexpected Hub module");
  }
  assert.deepEqual(mountedCatalogGroupsV1(index), mountedCatalogGroupsV1(expected), "Play must include the complete scoped group roster");
  assert.deepEqual(await read(issuedPath), scope, "Play scope changed while reading module index");
  return index;
}

/** 🎭️ Prepares the full managed Chromium before the browser checks acquire the retained Hub. */
export async function prepareMountedChromiumV1(workspace: string, signal: AbortSignal, executablePath?: string): Promise<string> {
  signal.throwIfAborted();
  if (executablePath) {
    const binary = resolve(workspace, executablePath);
    assert((await stat(binary)).isFile(), "The supplied Chromium path must be a file");
    signal.throwIfAborted();
    return binary;
  }
  const { chromium }: typeof import("playwright") = await loadPlaywrightV1(workspace);
  const binary = chromium.executablePath();
  if (!existsSync(binary)) {
    console.log("Provisioning full Chromium for mounted plugin group checks");
    await playwrightV1(["install", "chromium", "--no-shell", "--no-remove"], {
      cwd: workspace,
      root: workspace,
      signal,
      overrides: { PLAYWRIGHT_BROWSERS_PATH: process.env.PLAYWRIGHT_BROWSERS_PATH },
      onLine: line => console.log(line),
    });
  }
  signal.throwIfAborted();
  assert((await stat(binary)).isFile(), "Playwright must provision the expected full Chromium binary");
  return binary;
}

/** 🔁️ Drives the mounted React and WGPU lifecycle against the same isolated Hub and publication. */
export async function proveMountedPluginGroupsV1(workspace: string, hubOrigin: string, index: ModuleIndex, signal: AbortSignal, executablePath?: string): Promise<void> {
  assert(executablePath || await chromiumProvisioned(), "Provision Chromium through repo or set an explicit browser executable");
  const names = "plugin-groups-" + randomUUID();
  const run = managedPlayCommandV1(workspace);
  const catalogGroups = mountedCatalogGroupsV1(index);
  const checks = {
    react: async (url: URL) => {
      const { proveMountedReactPluginGroupsV1 } = await import("./react.ts");
      await proveMountedReactPluginGroupsV1(url, { executablePath, signal, catalogGroups });
    },
    wgpu: async (url: URL) => {
      const scoped = await readMountedWgpuCatalogV1(url, hubOrigin, index, signal);
      await proveMountedWgpuPluginGroupsV1(url, mountedCatalogGroupsV1(scoped), { executablePath, signal });
    },
  };
  const failures: Error[] = [];
  for (const renderer of ["react", "wgpu"] as const) {
    signal.throwIfAborted();
    try {
      await withManagedPlayV1(run, renderer, names + "-" + renderer, hubOrigin, signal, checks[renderer]);
    } catch (error) {
      failures.push(new Error("Mounted " + renderer + " Play check failed", { cause: error }));
    }
  }
  if (failures.length) throw new AggregateError(failures, "Mounted plugin group verification failed");
}
