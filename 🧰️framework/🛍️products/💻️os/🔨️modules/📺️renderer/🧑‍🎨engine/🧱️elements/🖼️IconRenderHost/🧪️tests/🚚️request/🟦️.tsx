import { configureHostPorts, type IconRenderRequest } from "@semio-tech/ui-react";
import { expect, it, vi } from "vitest";
import Ajv from "ajv";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import schema from "../../🧬️schema/📤️export-request/🔣️.json";
import { pageByteFileSources } from "../../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts";
import { byteFileUrl } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { renderIconRequest } from "../../🚚️request/🟦️.ts";
import fixture from "../🧫️fixtures/🚚️request/🔣️.json";
import shadows from "./shadow.json";

it("resolves preview and export asset transport without changing the shot", async () => {
  for (const sample of fixture.cases) {
    const received: IconRenderRequest[] = [];
    const restore = configureHostPorts({ iconRender: { render: async (request) => { received.push(request); return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" }; } } });
    const request: IconRenderRequest = { assetUrl: sample.url, camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 }, lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" }, width: 37, height: 19, format: "svg", shape: "ellipse" };
    try {
      await renderIconRequest(request);
      expect(received).toEqual([{ ...request, assetUrl: sample.transport }]);
      expect(new URL(received[0]!.assetUrl!, "https://host.example").href).toBe(new URL(sample.transport, "https://host.example").href);
      expect(request.assetUrl).toBe(sample.url);
    } finally { restore(); }
  }
});

it("admits drawing controls through the shared preview and export request using the schema", async () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  const delivered: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (request) => {
    delivered.push(request);
    return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" };
  } } });
  try {
    for (const entry of fixture.drawingCases) {
      const request: IconRenderRequest = {
        assetUrl: fixture.cases[0]!.url, format: "svg", width: 37, height: 19,
        camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
        lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
        drawing: entry.drawing as IconRenderRequest["drawing"],
      };
      expect(validate(request)).toBe("schemaAccepts" in entry ? entry.schemaAccepts : entry.accept);
      if (entry.accept) await expect(renderIconRequest(request)).resolves.toHaveProperty("dataUrl");
      else await expect(renderIconRequest(request)).rejects.toThrow("export schema");
    }
    expect(delivered).toHaveLength(fixture.drawingCases.filter((entry) => entry.accept).length);
  } finally {
    restore();
  }
});

it("refuses a shot above the shared pixel budget before rendering it", async () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  const rendered: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (request) => {
    rendered.push(request);
    return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" };
  } } });
  try {
    for (const { width, height, accept } of fixture.extentCases) {
      const request: IconRenderRequest = {
        assetUrl: fixture.cases[0]!.url, format: "svg", width, height,
        camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
        lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
      };
      expect(validate(request)).toBe(true);
      if (accept) await expect(renderIconRequest(request)).resolves.toHaveProperty("dataUrl");
      else await expect(renderIconRequest(request)).rejects.toThrow("pixel budget");
    }
    expect(rendered.map(({ width, height }) => [width, height])).toEqual(fixture.extentCases.filter(({ accept }) => accept).map(({ width, height }) => [width, height]));
  } finally { restore(); }
});

it("admits ordered assemblies through the shared request transport", async () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  const delivered: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (request) => {
    delivered.push(request);
    return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" };
  } } });
  try {
    for (const { input, accept, schemaAccepts } of fixture.assemblyCases) {
      const request = { ...input, format: "svg", width: 100, height: 100,
        camera: { position: [0, 0, 10], target: [0, 0, 0], zoom: 1 },
      } as IconRenderRequest;
      expect(validate(request)).toBe(schemaAccepts ?? accept);
      if (accept) await expect(renderIconRequest(request)).resolves.toHaveProperty("dataUrl");
      else await expect(renderIconRequest(request)).rejects.toThrow("export schema");
    }
    expect(delivered.map((request) => request.sources?.map(({ id, assetUrl, opacity }) => [id, assetUrl, opacity]))).toEqual([
      [], [["one", fixture.cases[0]!.transport, 0.25], ["two", fixture.cases[0]!.transport, undefined]], [["placed", fixture.cases[0]!.transport, 0.5]], [["tool", "/tool.glb", undefined]],
    ]);
    const placed = fixture.assemblyCases.find((entry) => entry.transformedBounds)!;
    const transform = delivered[2]?.sources?.[0]?.transform;
    expect(transform).toEqual({ position: [10, 0, 0], rotation: [0, 0, 0, 1], scale: [2, 3, 4] });
    const matrix = new Matrix4().compose(new Vector3(...transform!.position), new Quaternion(...transform!.rotation), new Vector3(...transform!.scale));
    const bounds = new Box3(new Vector3(-1, -1, -1), new Vector3(1, 1, 1)).applyMatrix4(matrix);
    expect([bounds.min.toArray(), bounds.max.toArray()]).toEqual(placed.transformedBounds);
  } finally { restore(); }
});


it("cancels a superseded byte-file preview before rendering", async () => {
  const request: IconRenderRequest = { assetUrl: byteFileUrl({ root: "00".repeat(32), byteSize: 17 })!, format: "svg", width: 37, height: 19,
    camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
    lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" } };
  const rendered: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (value) => { rendered.push(value); return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" }; } } });
  const pending = Promise.withResolvers<string>();
  const signals: (AbortSignal | undefined)[] = [];
  const load = vi.spyOn(pageByteFileSources, "load").mockImplementation(async (_url, signal) => {
    signals.push(signal);
    return pending.promise;
  });
  try {
    const controller = new AbortController();
    const old = renderIconRequest(request, controller.signal);
    expect(signals).toEqual([controller.signal]);
    controller.abort();
    pending.resolve("blob:resolved");
    await expect(old).rejects.toMatchObject({ name: "AbortError" });
    expect(rendered).toEqual([]);
    await renderIconRequest(request);
    expect(rendered).toHaveLength(1);
  } finally { load.mockRestore(); restore(); }
});

it.each(fixture.byteLease.outcomes)("holds each replicated source through a %s icon decode", async outcome => {
  const { content, sources } = fixture.byteLease;
  const bytes = new Blob([content]);
  const delivery = URL.createObjectURL(bytes);
  const original = byteFileUrl({ root: "ab".repeat(32), byteSize: bytes.size })!;
  const release = vi.fn(() => URL.revokeObjectURL(delivery));
  const retained = vi.spyOn(pageByteFileSources, "retain").mockReturnValue(release);
  const opened = vi.spyOn(pageByteFileSources, "load").mockResolvedValue(delivery);
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const failure = new Error("model decoding failed");
  const render = vi.fn(async (value: IconRenderRequest) => {
    entered.resolve();
    await finish.promise;
    expect(value.sources?.map(({ assetUrl }) => assetUrl)).toEqual(sources.map(() => delivery));
    const reply = await fetch(delivery);
    expect(await reply.text()).toBe(content);
    if (outcome === "failed") throw failure;
    return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" };
  });
  const restore = configureHostPorts({ iconRender: { render } });
  try {
    const request: IconRenderRequest = {
      sources: sources.map(id => ({ id, assetUrl: original })),
      camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
      width: 37, height: 19, format: "svg",
    };
    const pending = renderIconRequest(request);
    const settled = pending.then(() => null, (reason: unknown) => reason);
    await entered.promise;
    try {
      expect(retained.mock.calls).toEqual([[original]]);
      expect(opened).toHaveBeenCalledTimes(1);
      expect(release).not.toHaveBeenCalled();
    } finally { finish.resolve(); }
    expect(await settled).toBe(outcome === "failed" ? failure : null);
    expect(release).toHaveBeenCalledTimes(1);
    await expect(fetch(delivery)).rejects.toBeInstanceOf(TypeError);
  } finally { retained.mockRestore(); opened.mockRestore(); restore(); URL.revokeObjectURL(delivery); }
});

it("stops sibling assembly reads when one replicated source fails", async () => {
  const sources = fixture.byteLease.sources.map((id, index) => ({
    id, assetUrl: byteFileUrl({ root: index.toString(16).padStart(2, "0").repeat(32), byteSize: 17 })!,
  }));
  const failure = new Error("replicated source could not be read");
  let sibling: AbortSignal | undefined;
  const get = vi.spyOn(pageByteFileSources, "load").mockImplementation((url, signal) => {
    if (url === sources[0]?.assetUrl) return Promise.reject(failure);
    sibling = signal;
    return new Promise((_, reject) => {
      signal?.addEventListener("abort", () => reject(signal.reason), { once: true });
    });
  });
  const render = vi.fn(async () => ({ dataUrl: "data:image/svg+xml,%3Csvg/%3E" }));
  const restore = configureHostPorts({ iconRender: { render } });
  try {
    await expect(renderIconRequest({
      sources, camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
      width: 37, height: 19, format: "svg",
    })).rejects.toBe(failure);
    expect(get).toHaveBeenCalledTimes(2);
    expect(sibling?.aborted).toBe(true);
    expect(sibling?.reason).toBe(failure);
    expect(render).not.toHaveBeenCalled();
  } finally { get.mockRestore(); restore(); }
});

it("validates and transports shadow settings like the independent schema validator", async () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  const delivered: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (request) => { delivered.push(request); return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" }; } } });
  try {
    for (const { accept, ...shadow } of shadows) {
      const request: IconRenderRequest = { assetUrl: "mesh://shadow", format: "png", width: 64, height: 64, camera: { position: [0, 0, 5], target: [0, 0, 0], zoom: 1 }, shadowEnabled: true, ...shadow };
      expect(validate(request)).toBe(accept);
      if (accept) await expect(renderIconRequest(request)).resolves.toHaveProperty("dataUrl");
      else await expect(renderIconRequest(request)).rejects.toThrow("export schema");
    }
    expect(delivered.map(({ shadowOpacity, shadowSoftness }) => ({ shadowOpacity, shadowSoftness }))).toEqual(shadows.filter(({ accept }) => accept).map(({ accept, ...shadow }) => shadow));
  } finally { restore(); }
});
