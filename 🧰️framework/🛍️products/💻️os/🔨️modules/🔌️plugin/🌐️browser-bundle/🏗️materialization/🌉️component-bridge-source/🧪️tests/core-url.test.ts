import { describe, expect, it } from "bun:test";
import { pluginComponentBridgeSource } from "../🟦️.ts";

describe("component bridge core module URLs", () => {
  const source = pluginComponentBridgeSource("semio_x");
  const helpers = source.slice(source.indexOf("const COMPONENT_RECEIPTS"), source.indexOf("export async function createActorApi")).replaceAll("import.meta.url", "moduleUrl");
  const load = (receipt: unknown, moduleUrl: string) => new Function("fetch", "moduleUrl", `${helpers}
return { core: (name) => contentAddressedCoreUrl("semio_x", name) };`)(
    async () => receipt === null ? { ok: false } : { ok: true, json: async () => receipt }, moduleUrl) as { core: (name: string) => Promise<string> };

  it("asks the factory for every core by content, not by the page boot", async () => {
    expect(source).toContain("factory.instantiate(async (name) => coreModule(await contentAddressedCoreUrl(base, name))");
    expect(source).not.toContain('coreModule(versionedUrl("./" + name))');
  });

  it("names a core by the leading digest of the component's wasm so a reload asks for the same URL", async () => {
    const sha = "0123456789abcdef".repeat(4);
    const first = load({ wasmSha256: sha }, "http://h/🔌️plugin-modules/🏗️fem/🌉️bridge.js?v=111");
    const second = load({ wasmSha256: sha }, "http://h/🔌️plugin-modules/🏗️fem/🌉️bridge.js?v=222");
    const one = await first.core("semio_x.core.wasm"), two = await second.core("semio_x.core.wasm");
    expect(one).toBe(two);
    expect(new URL(one).searchParams.get("h")).toBe(sha.slice(0, 32));
    expect(new URL(one).searchParams.get("v")).toBeNull();
    expect(new URL(await first.core("semio_x.core2.wasm")).pathname).toEndWith("semio_x.core2.wasm");
  });

  it("falls back to the rebuild stamp without a valid receipt digest", async () => {
    for (const receipt of [null, { wasmSha256: "invalid" }, { wasmSha256: 333 }]) {
      const url = await load(receipt, "http://h/m/🌉️bridge.js?v=333").core("semio_x.core.wasm");
      expect(new URL(url).searchParams.get("v")).toBe("333");
      expect(new URL(url).searchParams.get("h")).toBeNull();
    }
  });
});
