// @vitest-environment jsdom
import { afterEach, expect, test, vi } from "vitest";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import product from "../../../../🧑‍💻dev/🎭️variants/📸️remodel/🛍️product/🔣️.json";
import schema from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛍️product/🧬️schema/🔣️.json";

vi.mock("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🪝️host-ports/🕸️wasm-bindings/🟦️.ts", () => ({ WASM_BINDINGS_V1: {} }));
vi.mock("@semio-tech/plugin-registry/hub-source/service-worker?worker&url", () => ({ default: "/service-worker.js" }));

vi.mock("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx", async () => {
  const { createElement } = await import("react");
  const { useShellProduct, productOffersV1, productOffersProjectionV1, productAcceptV1 } = await import("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛍️product/🟦️.ts");
  return {
    FrameworkOsShell: () => {
      const value = useShellProduct();
      return createElement("output", { "data-product": JSON.stringify({
        hidden: productOffersV1(value, fixture.hidden),
        visible: productOffersV1(value, fixture.visible),
        excludedProjection: productOffersProjectionV1(value, fixture.excludedProjection),
        includedProjection: productOffersProjectionV1(value, fixture.includedProjection),
        panel: value.panelOrder.includes(fixture.panel),
        picker: productAcceptV1(value, fixture.picker, "fallback"),
        singleStrip: value.singleStrip,
      }) });
    },
  };
});

vi.mock("@semio-tech/framework-renderer-react", async () => {
  const { bootFrameworkOs } = await import("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🟦️.tsx");
  return { bootFrameworkOs };
});

vi.mock("@semio-tech/s-dev-catalog-ts", () => ({
  composeSpecificOsCatalogV1: () => ({ rows: {
    version: 1,
    targets: [{ pluginId: fixture.variant, wasmOut: "remodel.wasm", role: "plugin", moduleUrl: fixture.moduleUrl, capabilities: [], dependsOn: [], contributes: [], consumes: [], activationEvents: [] }],
    hosts: [],
    playgrounds: [{ variant: fixture.variant, pluginId: fixture.variant, app: fixture.app, aliases: [] }],
  } }),
}));

function serveDescriptor(descriptor: unknown) {
  const requests: string[] = [];
  vi.stubGlobal("fetch", vi.fn(async (input: RequestInfo | URL) => {
    const url = String(input);
    requests.push(url);
    if (url !== fixture.descriptorUrl) throw new Error(`Unexpected network request: ${url}`);
    return new Response(JSON.stringify(descriptor), { headers: { "content-type": "application/json" } });
  }));
  return requests;
}

afterEach(() => {
  window.dispatchEvent(new Event("pagehide"));
  document.body.replaceChildren();
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

test("authored Remodel product reaches the React shell consumer and absent metadata keeps the whole shell", async () => {
  expect(new Ajv().validate(schema, product)).toBe(true);
  const requests = serveDescriptor(fixture.descriptor);
  document.body.innerHTML = '<main id="root"></main>';
  vi.stubEnv("VITE_SEMIO_PLUGIN", fixture.variant);
  await import("../../../../🧑‍💻dev/🎭️variants/📸️remodel/🚀️entry/🟦️.ts");
  expect(requests).toEqual([fixture.descriptorUrl]);
  await vi.waitFor(() => expect(document.querySelector("output")).not.toBeNull());
  const output = () => JSON.parse(document.querySelector("output")!.dataset.product!);
  expect(output()).toEqual({
    hidden: false,
    visible: true,
    excludedProjection: false,
    includedProjection: true,
    panel: true,
    picker: product.pickers[fixture.picker as keyof typeof product.pickers],
    singleStrip: true,
  });
  window.dispatchEvent(new Event("pagehide"));
  const { bootFrameworkOsDev } = await import("@semio-tech/framework-os-dev");
  const { composeSpecificOsCatalogV1 } = await import("@semio-tech/s-dev-catalog-ts");
  const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} };
  const mounted = await bootFrameworkOsDev({ catalogRows: composeSpecificOsCatalogV1(location.href, admission).rows, variant: fixture.variant, admission, brands: [] });
  try {
    expect(requests).toEqual([fixture.descriptorUrl, fixture.descriptorUrl]);
    await vi.waitFor(() => expect(document.querySelector("output")).not.toBeNull());
    expect(output()).toEqual({ hidden: true, visible: true, excludedProjection: true, includedProjection: true, panel: false, picker: "fallback", singleStrip: false });
  } finally {
    mounted.dispose();
  }
}, 30000);

test("real boot rejects a descriptor owned by another plugin before mounting", async () => {
  const requests = serveDescriptor({ ...fixture.descriptor, manifest: { ...fixture.descriptor.manifest, pluginId: "other" } });
  vi.spyOn(console, "error").mockImplementation(() => {});
  document.body.innerHTML = '<main id="root"></main>';
  const { bootFrameworkOsDev } = await import("@semio-tech/framework-os-dev");
  const { composeSpecificOsCatalogV1 } = await import("@semio-tech/s-dev-catalog-ts");
  const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} };
  await expect(bootFrameworkOsDev({ catalogRows: composeSpecificOsCatalogV1(location.href, admission).rows, variant: fixture.variant, admission, brands: [] })).rejects.toThrow("plugin.descriptor-identity-mismatch");
  expect(requests).toEqual([fixture.descriptorUrl]);
  expect(document.querySelector("output")).toBeNull();
}, 30000);
