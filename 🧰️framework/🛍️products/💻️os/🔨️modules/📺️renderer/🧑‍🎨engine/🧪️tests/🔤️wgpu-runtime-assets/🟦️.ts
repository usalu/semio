/** 🧪️ Runtime asset delivery to the wgpu renderer: the seven channel files, their routes, the installer and the host boot order. */
import { describe, expect, it } from "vitest";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { RUNTIME_ASSET_CHANNELS, RUNTIME_ASSET_FILES, installRuntimeAssets, runtimeAssetDeliveries, type RuntimeAssetBindings } from "../../../../../../../🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../..");
const canvas = join(repoRoot, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets");
const fixture = JSON.parse(readFileSync(join(canvas, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8")) as { channels: { id: string; route: string; directory: string }[]; assets: { role: string; channel: string; file: string; bytes?: number }[] };

const page = "https://play.invalid/os/index.html";
const payload = (file: string): Uint8Array => Uint8Array.from(Array.from(file, ch => ch.codePointAt(0)! & 255));
const urlOf = (route: string, file: string): string => new URL(`${route}/${encodeURIComponent(file)}`, page).href;

type BootStep = string;

/** 🎞️ Runs the frame Worker's real `boot` once over a fake renderer module, host scope and network; the fake bootstrap closes the Worker's boot so the run ends there. */
async function bootFrameWorker(assets: (url: string) => Response): Promise<{ steps: BootStep[]; faults: unknown[] }> {
  const steps: BootStep[] = [];
  const faults: unknown[] = [];
  const served = new Set(RUNTIME_ASSET_FILES.map(({ route, file }) => urlOf(route, file)));
  const worker = "../../🎯️targets/🧊️wgpu/🎞️frame-worker";
  let state: typeof import("../../🎯️targets/🧊️wgpu/🎞️frame-worker/🧵️state/🟦️.ts") | undefined;
  const fakes = {
    self: globalThis,
    location: { href: page, search: "" },
    postMessage: (message: { kind: string; stage?: string }) => {
      if (message.kind === "boot-progress") steps.push(message.stage!);
      if (message.kind === "fault") faults.push(message);
    },
    fetch: async (url: string) => (served.has(url) ? assets(url) : new Response(null, { status: 404 })),
    semioFakeRenderer: {
      init: () => (steps.push("instantiate"), { memory: new WebAssembly.Memory({ initial: 1 }) }),
      install: () => void steps.push("install"),
      bootstrap: () => {
        steps.push("bootstrap");
        state!.setClosing(true);
        throw new Error("fake bootstrap ends the run");
      },
    },
  };
  const previous = Object.keys(fakes).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)] as const);
  for (const [key, value] of Object.entries(fakes)) Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
  try {
    state = await import(`${worker}/🧵️state/🟦️.ts`) as NonNullable<typeof state>;
    const { boot } = (await import(`${worker}/🔌️boot-and-plugins/🟦️.ts`)) as typeof import("../../🎯️targets/🧊️wgpu/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts");
    await boot({
      kind: "boot",
      extensionStoreConfigured: false,
      lifecycle: 1,
      bindingsModuleUrl: join(dirname(fileURLToPath(import.meta.url)), "🧫️fixtures/🎞️fake-renderer/🟦️.ts"),
      bindingsWasmUrl: "https://play.invalid/renderer.wasm",
      descriptor: { pluginVariant: "none" },
      storage: {},
      appearance: { preference: "system", systemDark: false },
      platform: "other",
      locale: "en",
      catalog: { version: 1, targets: [], hosts: [], playgrounds: [] },
      plugins: [],
      pluginRegistrySelection: "all",
    } as unknown as Parameters<typeof boot>[0]);
    if (state.pendingFault) faults.push(state.pendingFault.detail);
    state.setClosing(false);
    state.setLifecycle(0);
  } finally {
    for (const [key, descriptor] of previous) descriptor ? Object.defineProperty(globalThis, key, descriptor) : Reflect.deleteProperty(globalThis, key);
  }
  return { steps, faults };
}

describe("runtime asset delivery to the wgpu renderer", () => {
  it("names exactly the Rust port's seven assets, in catalog order, and every file that is checked in exists with the fixture's size", () => {
    expect(RUNTIME_ASSET_CHANNELS.map(({ id, route, directory }) => ({ id, route, directory }))).toEqual(fixture.channels);
    expect(RUNTIME_ASSET_FILES.map(({ channel, file }) => ({ channel, file }))).toEqual(fixture.assets.map(({ channel, file }) => ({ channel, file })));
    for (const row of fixture.assets) {
      const directory = fixture.channels.find(channel => channel.id === row.channel)!.directory;
      if (row.bytes === undefined) continue;
      expect(statSync(join(repoRoot, directory, row.file)).size, row.role).toBe(row.bytes);
    }
    const rust = readFileSync(join(canvas, "🦀️.rs"), "utf8");
    for (const channel of fixture.channels) expect(rust).toContain(`"${channel.directory}"`);
    for (const row of fixture.assets.filter(asset => asset.channel !== "compiler-fonts")) expect(rust).toContain(`"${row.file}"`);
    const world = readFileSync(join(repoRoot, "🧰️framework/🔨️modules/📚️compiler/🌍️world/🦀️.rs"), "utf8");
    const declared = [...world.matchAll(/FontRole::\w+ => "([^"]+)",/gu)].map(match => match[1]);
    expect(declared).toEqual(fixture.assets.filter(asset => asset.channel === "compiler-fonts").map(asset => asset.file));
  });

  it("fetches the seven served files and installs them in one call, in catalog order", async () => {
    const requested: string[] = [];
    const calls: Uint8Array[][] = [];
    const bindings: RuntimeAssetBindings = { semioSetRuntimeAssets: (...assets) => void calls.push(assets) };
    const installed = await installRuntimeAssets(bindings, page, async url => {
      requested.push(url);
      const file = decodeURIComponent(url.slice(url.lastIndexOf("/") + 1));
      return new Response(new Uint8Array(payload(file)));
    });
    expect(installed).toBe(true);
    expect([...requested].sort()).toEqual(RUNTIME_ASSET_FILES.map(({ route, file }) => urlOf(route, file)).sort());
    expect(requested).toHaveLength(7);
    expect(calls).toHaveLength(1);
    expect(calls[0]).toEqual(RUNTIME_ASSET_FILES.map(({ file }) => payload(file)));
  });

  it("installs nothing and fetches nothing when the renderer module has no asset door", async () => {
    let fetched = 0;
    expect(await installRuntimeAssets({}, page, async () => (fetched++, new Response(new Uint8Array(1))))).toBe(false);
    expect(fetched).toBe(0);
  });

  it("rejects a missing asset and never installs a partial set", async () => {
    let installs = 0;
    const bindings: RuntimeAssetBindings = { semioSetRuntimeAssets: () => void installs++ };
    const last = RUNTIME_ASSET_FILES.at(-1)!;
    await expect(installRuntimeAssets(bindings, page, async url => (url === urlOf(last.route, last.file) ? new Response("no", { status: 404 }) : new Response(new Uint8Array(2))))).rejects.toThrow(/runtime-assets: 404/u);
    expect(installs).toBe(0);
  });

  it("is served by every host that serves the wgpu renderer module", () => {
    expect(runtimeAssetDeliveries()).toEqual(RUNTIME_ASSET_CHANNELS.map(({ route, directory }) => ({ kind: "static-dir", route, root: directory })));
    const devBuilder = readFileSync(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts"), "utf8");
    expect(devBuilder).toContain("...runtimeAssetDeliveries(),");
    const scope = readFileSync(join(repoRoot, ".storybook/📖️stories/🧭️coordination/🟦️.ts"), "utf8");
    expect(scope).toContain("      ...runtimeAssetDeliveries(),\n      { kind: \"static-dir\", route: \"/renderer-modules\"");
    const storybook = readFileSync(join(repoRoot, ".storybook/main.ts"), "utf8");
    expect(storybook).toContain("...RUNTIME_ASSET_CHANNELS.map(({ route, directory }) => ({ from: resolve(repoRootPath, directory), to: route }))");
    const server = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🎯️targets/🧊️wgpu/🌐️server/🟦️.ts"), "utf8");
    expect(server.replace(/\s+/gu, "")).toContain("...RUNTIME_ASSET_CHANNELS.map(({ route, directory }) => [route, resolve(options.workspace, directory)] as const)".replace(/\s+/gu, ""));
    for (const channel of RUNTIME_ASSET_CHANNELS) expect(existsSync(join(repoRoot, channel.directory)) || channel.id === "icon-pack", channel.id).toBe(true);
  });

  it("keeps booting, and says why, when the assets cannot be fetched", async () => {
    const { steps, faults } = await bootFrameWorker(() => new Response("no", { status: 404 }));
    const reported = steps.findIndex(step => step.startsWith("runtime-assets-fault: runtime-assets: 404"));
    expect(reported, [...steps, ...faults].join(" | ")).toBeGreaterThan(-1);
    expect(steps.indexOf("bootstrap"), steps.join(" | ")).toBeGreaterThan(reported);
    expect(steps).not.toContain("install");
    expect(faults).toEqual([]);
  });

  it("boots the renderer wasm, then installs the assets, then calls the renderer bootstrap that first resolves an icon", async () => {
    const { steps, faults } = await bootFrameWorker(() => new Response(new Uint8Array(1)));
    expect(steps.filter(step => ["instantiate", "install", "bootstrap"].includes(step)), steps.join(" | ")).toEqual(["instantiate", "install", "bootstrap"]);
    expect(steps.some(step => step.startsWith("runtime-assets-fault"))).toBe(false);
    expect(faults).toEqual([]);
  });
});
