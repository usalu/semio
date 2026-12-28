/** ⚡ Verifies the emitted category index and its exact-document bootstrap. */
import { runInNewContext } from "node:vm";
import { describe, expect, it, vi } from "vitest";
import { modelHeadHints, modelHeadHintScript } from "../../🏗️builder/🌐️vite/⚡️model-head/🟦️.ts";

const categories = [{ id: "humans", folder: "👤️humans" }, { id: "vehicles", folder: "🚜️vehicles" }];
const chunks = [
  { facadeModuleId: "\0staffage-head:C:\\repo\\🗂️catalog\\👤️humans\\walking-commuter\\🔣️.json.mjs", fileName: "assets/🔣️.json-x.js" },
  { facadeModuleId: "\0staffage-head:/repo/🗂️catalog/🚜️vehicles/city-car/🔣️.json.mjs", fileName: "assets/car.js" },
  { facadeModuleId: "\0staffage-asset:/repo/🗂️catalog/👤️humans/walking-commuter/🔣️.json.mjs", fileName: "assets/full.js" },
];
const hints = { humans: "/assets/staffage-model-heads-humans-2a.js" };
const href = "/assets/walking-head.js";

function bootstrap(hash: string, navigation: { saveData?: boolean; effectiveType?: string; language?: string; recovery?: boolean; stale?: boolean } = {}) {
  const request = vi.fn(async (_url: string) => ({
    ok: true,
    json: async () => ({ "walking-commuter": href, other: "/assets/other.js", malicious: "https://example.test/no.js" }),
  }));
  const append = vi.fn();
  const location = { href: "https://staffage.example/" + hash, hash };
  const dom = { documentElement: { hasAttribute: () => navigation.recovery === true }, head: { append }, createElement: () => ({}) };
  const code = runInNewContext(modelHeadHintScript(hints), {
    document: dom,
    location,
    navigator: { onLine: true, languages: [navigation.language ?? "en-US"], connection: navigation },
    fetch: navigation.stale ? (url: string) => { location.hash = "#/"; return request(url); } : request,
    URL,
    URLSearchParams,
  });
  return { request, append, code };
}

describe("early direct model head", () => {
  it("uses portable catalog paths, includes only head modules and emits deterministic category indexes", () => {
    const indexes = modelHeadHints(categories, chunks);
    expect(indexes.map(({ category }) => category)).toEqual(["humans", "vehicles"]);
    expect(JSON.parse(indexes[0]!.source)).toEqual({ "walking-commuter": "/assets/🔣️.json-x.js" });
    expect(indexes[0]!.file).toMatch(/^assets\/staffage-model-heads-humans-[a-f0-9]{16}\.json$/u);
    expect(modelHeadHints(categories, [...chunks].reverse())).toEqual(indexes);
  });

  it("loads only the requested category and issues one same-origin module preload for an explicit model link", async () => {
    const { request, append, code } = bootstrap("#/humans/walking-commuter?vp=model&scale=50");
    await code;
    expect(request).toHaveBeenCalledExactlyOnceWith(hints.humans);
    expect(append).toHaveBeenCalledExactlyOnceWith({ rel: "modulepreload", crossOrigin: "anonymous", href: new URL(href, "https://staffage.example/").href });
  });

  it.each([
    ["#/", {}],
    ["#/humans/walking-commuter", {}],
    ["#/humans/walking-commuter?vp=model&vl=all", {}],
    ["#/humans/walking-commuter?vp=model&dw=custom", {}],
    ["#/humans/walking-commuter?vp=model", { saveData: true }],
    ["#/humans/walking-commuter?vp=model", { effectiveType: "2g" }],
    ["#/humans/walking-commuter?vp=model", { language: "fr" }],
    ["#/humans/walking-commuter?vp=model", { recovery: true }],
    ["#/vehicles/city-car?vp=model", {}],
  ] satisfies readonly [string, Parameters<typeof bootstrap>[1]][])("does not fetch an index for an ineligible route or connection %s", async (hash, options) => {
    const { request, append, code } = bootstrap(hash, options);
    await code;
    expect(request).not.toHaveBeenCalled();
    expect(append).not.toHaveBeenCalled();
  });

  it.each(["walking-commuter", "malicious", "unknown"])("drops stale or invalid head hints for %s", async (asset) => {
    const { request, append, code } = bootstrap(`#/humans/${asset}?vp=model`, { stale: asset === "walking-commuter" });
    await code;
    expect(request).toHaveBeenCalledOnce();
    expect(append).not.toHaveBeenCalled();
  });
});
