// @vitest-environment jsdom

import Ajv from "ajv";
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { configureHostPorts, uiI18n, type IconRenderRequest } from "@semio-tech/ui-react";
import { afterEach, expect, it, vi } from "vitest";
import { IconRenderHost } from "../../🟦️.tsx";
import { drawnPictureV1 } from "../../🖨️drawn-picture/🟦️.ts";
import fixture from "../🧫️fixtures/🏷️status/🔣️.json";
import qualityNotices from "../🧫️fixtures/quality-notices.json";
import drawingFixture from "../🧫️fixtures/📤️svg-export/🔣️.json";
import requestSchema from "../../🧬️schema/📤️export-request/🔣️.json";
import rasterFixture from "../🧫️fixtures/📤️raster-export/🔣️.json";

afterEach(cleanup);

it("requests a bounded raster preview without changing the saved shot geometry", async () => {
  await uiI18n.changeLanguage("en");
  const [width, height] = rasterFixture.previewSizes[1]!.shot as [number, number];
  const calls: unknown[][] = [];
  const restore = configureHostPorts({ iconRender: { render: async (...args) => {
    calls.push(args);
    return { dataUrl: "data:image/png;base64,AA==" };
  } } });
  try {
    const request: IconRenderRequest = { assetUrl: "mesh://status", camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 }, width, height, format: "png", background: "#10203080" };
    const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "large-shot-test", controllerId: "large-shot-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
    await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
    expect(calls).toHaveLength(1);
    expect(calls[0]?.[0]).toMatchObject({ width, height, camera: request.camera });
    expect(calls[0]?.[3]).toEqual({ rasterPreview: true });
    expect(view.container.textContent).toContain(`${width}×${height}`);
    expect(view.container.querySelector<HTMLElement>("[data-icon-shot-frame]")?.style.background).toMatch(/^(#ffffff|rgb\(255, 255, 255\))/);
  } finally { cleanup(); restore(); }
});

it("retries a failed preview without changing the shot", async () => {
  await uiI18n.changeLanguage("en");
  const calls: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: async (request) => {
    calls.push(request);
    if (calls.length === 1) throw new Error(fixture.diagnostic);
    return { dataUrl: "data:image/svg+xml,%3Csvg/%3E" };
  } } });
  try {
    const request: IconRenderRequest = { assetUrl: "mesh://status", camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "svg" };
    const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "retry-test", controllerId: "retry-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
    await waitFor(() => expect(view.getByRole("alert").textContent).toContain(fixture.diagnostic));
    fireEvent.click(view.getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
    expect(calls).toHaveLength(2);
    expect(calls[1]).toEqual(calls[0]);
  } finally { cleanup(); restore(); }
});

it("renders actual icon host states in each selected language", async () => {
  for (const pack of fixture.locales) {
    if (pack.locale !== "en" && pack.locale !== "de") throw new Error("Invalid fixture locale");
    await uiI18n.changeLanguage(pack.locale);
    for (const sample of fixture.cases) {
      const restore = configureHostPorts({ iconRender: { render: () => sample.resident
        ? Promise.resolve({ dataUrl: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E" })
        : sample.faulted || sample.assetMiss ? Promise.reject(new Error(fixture.diagnostic)) : new Promise(() => {}) } });
      try {
        const request = { assetUrl: "mesh://status", camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "svg" };
        const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "status-test", controllerId: "status-test", componentKind: "icon-render", ...(sample.request ? { iconRender: { requestJson: JSON.stringify(request) } } : {}) }} onAction={() => {}} />);
        if (sample.state === "ready") {
          await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
          await waitFor(() => {
            for (const label of Object.values(pack.labels).filter(Boolean)) expect(view.container.textContent).not.toContain(label!);
          });
        } else {
          await waitFor(() => expect(view.getByText(pack.labels[sample.state as "empty" | "rendering" | "failed"])).toBeTruthy());
          expect(view.container.querySelector("img")).toBeNull();
          if (sample.state === "failed") expect(view.getByText(fixture.diagnostic)).toBeTruthy();
        }
      } finally {
        cleanup();
        restore();
      }
    }
  }
});

it("replaces a pending preview and lays a translucent drawing on white paper", async () => {
  await uiI18n.changeLanguage("en");
  const translucent = drawingFixture.drawingCases.find(sample => sample.backgroundOpacity);
  if (!translucent?.background) throw new Error("Missing translucent background fixture");
  const before: IconRenderRequest = {
    assetUrl: "mesh://status", camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 },
    width: 256, height: 128, format: "svg", background: translucent.background,
    lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
  };
  const after: IconRenderRequest = { ...before, drawing: { background: true, fill: false, hiddenLines: true } };
  const hidden: IconRenderRequest = { ...after, drawing: { ...after.drawing, background: false } };
  const calls: { request: IconRenderRequest; signal?: AbortSignal }[] = [];
  const restore = configureHostPorts({ iconRender: {
    render: (request, signal) => {
      calls.push({ request, signal });
      return request.drawing ? Promise.resolve({ dataUrl: "data:image/svg+xml,%3Csvg/%3E" }) : new Promise(() => {});
    },
  } });
  const preview = (request: IconRenderRequest) => (
    <IconRenderHost node={{ type: "componentScene", surfaceId: "draw-preview", controllerId: "draw-preview", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />
  );
  try {
    const view = render(preview(before));
    await waitFor(() => expect(calls).toHaveLength(1));
    expect(calls[0]?.signal?.aborted).toBe(false);
    const background = () => view.container.querySelector<HTMLElement>("[data-icon-shot-frame]")?.style.background;
    expect(background()).toMatch(/^(#ffffff|rgb\(255, 255, 255\))/);
    view.rerender(preview(after));
    await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
    expect(calls[0]?.signal?.aborted).toBe(true);
    expect(calls[1]?.request.drawing).toEqual(after.drawing);
    expect(background()).toMatch(/^(#ffffff|rgb\(255, 255, 255\))/);
    view.rerender(preview(hidden));
    await waitFor(() => expect(calls).toHaveLength(3));
    expect(background()).toMatch(/^(#ffffff|rgb\(255, 255, 255\))/);
  } finally {
    cleanup();
    restore();
  }
});

it("reports completed rendering stages and cancels the exact preview", async () => {
  for (const [locale, cancel, cancelled] of [
    ["en", "Cancel", "Rendering cancelled."],
    ["de", "Abbrechen", "Rendern abgebrochen."],
  ] as const) {
    await uiI18n.changeLanguage(locale);
    let running: AbortSignal | undefined;
    let report: ((completed: number, total: number) => void) | undefined;
    const restore = configureHostPorts({ iconRender: {
      render: (...args: unknown[]) => {
        running = args[1] as AbortSignal;
        report = args[2] as typeof report;
        report?.(2, 4);
        return new Promise(() => {});
      },
    } });
    try {
      const request = { assetUrl: "mesh://status", camera: { position: [0,-5,0], target: [0,0,0], zoom: 1 }, width: 256, height: 128, format: "svg" };
      const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "progress-test", controllerId: "progress-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
      await waitFor(() => expect(view.container.querySelector("progress")).not.toBeNull());
      const progress = view.container.querySelector("progress")!;
      await waitFor(() => expect(progress.getAttribute("value")).toBe("2"));
      expect(progress.getAttribute("max")).toBe("4");
      fireEvent.click(view.getByRole("button", { name: cancel }));
      expect(running?.aborted).toBe(true);
      report?.(3, 4);
      expect(view.getByText(cancelled)).toBeTruthy();
      expect(view.container.querySelector("progress")).toBeNull();
    } finally { cleanup(); restore(); }
  }
});

it("keeps the previous drawing visible with progress and starts only the newest request of a burst", async () => {
  await uiI18n.changeLanguage("en");
  const calls: IconRenderRequest[] = [];
  const restore = configureHostPorts({ iconRender: { render: (request) => {
    calls.push(request);
    return calls.length === 1 ? Promise.resolve({ dataUrl: "data:image/svg+xml,%3Csvg/%3E" }) : new Promise(() => {});
  } } });
  const view = (zoom: number) => {
    const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom }, width: 256, height: 128, format: "svg" };
    return <IconRenderHost node={{ type: "componentScene", surfaceId: "burst-test", controllerId: "burst-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />;
  };
  try {
    const rendered = render(view(1));
    await waitFor(() => expect(rendered.container.querySelector("img")).not.toBeNull());
    expect(rendered.container.querySelector("progress")).toBeNull();
    for (const zoom of [2, 3, 4]) rendered.rerender(view(zoom));
    await waitFor(() => expect(calls).toHaveLength(2));
    expect(calls[1]?.camera.zoom).toBe(4);
    expect(rendered.container.querySelector("img")).not.toBeNull();
    expect(rendered.container.querySelector("progress")).not.toBeNull();
  } finally {
    cleanup();
    restore();
  }
});

it("keeps the previous preview and frame through a failed replacement", async () => {
  await uiI18n.changeLanguage("en");
  const { shown, pending } = fixture.replacement;
  const previous = "data:image/svg+xml,%3Csvg%20id=%22previous%22/%3E";
  const updated = "data:image/svg+xml,%3Csvg%20id=%22updated%22/%3E";
  let attempts = 0;
  let fail: (reason: Error) => void = () => {};
  const restore = configureHostPorts({ iconRender: { render: (request) => {
    if (request.width === shown.width) return Promise.resolve({ dataUrl: previous });
    attempts += 1;
    return attempts === 1 ? new Promise((_, reject) => { fail = reject; }) : Promise.resolve({ dataUrl: updated });
  } } });
  const scene = (frame: typeof shown) => {
    const request = { ...frame, assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, format: "svg" };
    return <IconRenderHost node={{ type: "componentScene", surfaceId: "replacement-test", controllerId: "replacement-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />;
  };
  try {
    const view = render(scene(shown));
    const preview = () => view.getByRole("img", { name: "Icon shot" }).getAttribute("src");
    const frame = () => view.container.querySelector<HTMLElement>("[data-icon-shot-frame]");
    const expectFrame = (geometry: typeof shown) => {
      expect(frame()?.style.aspectRatio).toBe(`${geometry.width} / ${geometry.height}`);
      expect(frame()?.getAttribute("data-icon-shot-shape")).toBe(geometry.shape);
    };
    await waitFor(() => expect(preview()).toBe(previous));
    view.rerender(scene(pending));
    await waitFor(() => expect(attempts).toBe(1));
    expectFrame(shown);
    expect(preview()).toBe(previous);
    fail(new Error(fixture.diagnostic));
    await waitFor(() => expect(view.getByRole("alert").textContent).toContain(fixture.diagnostic));
    expectFrame(shown);
    expect(preview()).toBe(previous);
    fireEvent.click(view.getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(preview()).toBe(updated));
    expectFrame(pending);
  } finally { cleanup(); restore(); }
});

it.each(fixture.sharpen.stops)("keeps %s sharpening stopped across zoom and retries only full resolution", async (stop) => {
  await uiI18n.changeLanguage("en");
  const { viewport, shot, previewWidth } = fixture.sharpen;
  const coarse = "data:image/png;base64,AA==";
  const sharp = "data:image/png;base64,AQ==";
  const stages: { bounded: boolean; signal: AbortSignal | undefined }[] = [];
  let finish: (result: { dataUrl: string }) => void = () => {};
  let fail: (reason: Error) => void = () => {};
  vi.stubGlobal("devicePixelRatio", 1);
  vi.spyOn(Element.prototype, "clientWidth", "get").mockReturnValue(viewport[0]!);
  vi.spyOn(Element.prototype, "clientHeight", "get").mockReturnValue(viewport[1]!);
  const restore = configureHostPorts({ iconRender: { render: (_request, signal, _progress, options) => {
    stages.push({ bounded: options?.rasterPreview === true, signal });
    if (options?.rasterPreview) return Promise.resolve({ dataUrl: coarse });
    if (stages.filter(stage => !stage.bounded).length > 1) return Promise.resolve({ dataUrl: sharp });
    return new Promise((resolve, reject) => { finish = resolve; fail = reject; });
  } } });
  try {
    const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: shot[0], height: shot[1], format: "png" };
    const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "sharpen-test", controllerId: "sharpen-test", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
    const image = () => view.getByRole("img", { name: "Icon shot" });
    await waitFor(() => expect(image().getAttribute("src")).toBe(coarse));
    Object.defineProperty(image(), "naturalWidth", { value: previewWidth });
    act(() => { image().dispatchEvent(new Event("load")); });
    await waitFor(() => expect(stages.map(stage => stage.bounded)).toEqual([true, false]));
    if (stop === "cancelled") {
      fireEvent.click(view.getByRole("button", { name: "Cancel" }));
      expect(stages[1]?.signal?.aborted).toBe(true);
    } else {
      fail(new Error(fixture.diagnostic));
      await waitFor(() => expect(view.getByRole("alert").textContent).toContain(fixture.diagnostic));
    }
    for (const name of ["Zoom out", "Fit"]) {
      fireEvent.click(view.getByRole("button", { name }));
      expect(image().style.width).not.toBe("");
      await waitFor(() => expect(image().style.width).toBe(""));
    }
    await act(async () => finish({ dataUrl: "data:image/png;base64,Ag==" }));
    expect(stages.map(stage => stage.bounded)).toEqual([true, false]);
    expect(image().getAttribute("src")).toBe(coarse);
    fireEvent.click(view.getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(image().getAttribute("src")).toBe(sharp));
    expect(stages.map(stage => stage.bounded)).toEqual([true, false, false]);
  } finally { cleanup(); restore(); vi.restoreAllMocks(); vi.unstubAllGlobals(); }
});

it("refuses malformed drawing scenes before mounting controls and recovers on replacement", async () => {
  await uiI18n.changeLanguage("de");
  const valid = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "svg" };
  const validate = new Ajv({ strict: false }).compile(requestSchema);
  expect(validate(valid)).toBe(true);
  const renderShot = vi.fn(async () => ({ dataUrl: "data:image/svg+xml,%3Csvg/%3E" }));
  const restore = configureHostPorts({ iconRender: { render: renderShot } });
  const scene = (requestJson: string) => <IconRenderHost node={{ type: "componentScene", surfaceId: "malformed-shot", controllerId: "malformed-shot", componentKind: "icon-render", iconRender: { requestJson } }} onAction={() => {}} />;
  try {
    const view = render(scene(JSON.stringify({ ...valid, ...fixture.malformed[0] })));
    const expectRejected = () => {
      expect(view.getByRole("alert").textContent).toContain(fixture.locales[1]?.labels.failed);
      expect(view.container.querySelector("[data-drawing-viewport]")).toBeNull();
      expect(renderShot).not.toHaveBeenCalled();
    };
    expectRejected();
    for (const patch of fixture.malformed) {
      const bad = { ...valid, ...patch };
      expect(validate(bad)).toBe(false);
      view.rerender(scene(JSON.stringify(bad)));
      expectRejected();
    }
    view.rerender(scene("{"));
    expectRejected();
    view.rerender(scene(JSON.stringify(valid)));
    await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
    expect(renderShot).toHaveBeenCalledTimes(1);
  } finally { cleanup(); restore(); }
});


it("reports source-mesh approximation for the current preview in each language", async () => {
  for (const pack of fixture.locales) {
    if (pack.locale !== "en" && pack.locale !== "de") throw new Error(`Unknown fixture locale ${pack.locale}`);
    await uiI18n.changeLanguage(pack.locale);
    const restore = configureHostPorts({ iconRender: { render: async request => request.width === 256
      ? { dataUrl: "data:image/svg+xml,%3Csvg/%3E", diagnostics: [{ code: "source-mesh-approximation" }] }
      : { dataUrl: "data:image/svg+xml,%3Csvg%20id=%22exact%22/%3E" } } });
    try {
      const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "svg" };
      const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "approximation", controllerId: "approximation", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
      await waitFor(() => expect(view.getByText(pack.approximation).closest("[role=status]")).not.toBeNull());
      expect(view.container.querySelector("img")).not.toBeNull();
      view.rerender(<IconRenderHost node={{ type: "componentScene", surfaceId: "approximation", controllerId: "approximation", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify({ ...request, width: 257 }) } }} onAction={() => {}} />);
      await waitFor(() => expect(view.container.querySelector("img")?.getAttribute("src")).toContain("exact"));
      expect(view.container.textContent).not.toContain(pack.approximation);
    } finally { cleanup(); restore(); }
  }
});


it("reports quality notices only for the current preview", async () => {
  for (const sample of qualityNotices) for (const locale of ["en", "de"] as const) {
    const label = sample[locale];
    await uiI18n.changeLanguage(locale);
    const restore = configureHostPorts({ iconRender: { render: async request => request.width === 256
      ? { dataUrl: "data:image/svg+xml,%3Csvg/%3E", diagnostics: [{ code: sample.code as "native-bore-fallback" | "texture-mask-approximation" }] }
      : { dataUrl: "data:image/svg+xml,%3Csvg%20id=%22exact%22/%3E" } } });
    try {
      const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "svg" };
      const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "fallback", controllerId: "fallback", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />);
      await waitFor(() => expect(view.getByText(label).closest("[role=status]")).not.toBeNull());
      view.rerender(<IconRenderHost node={{ type: "componentScene", surfaceId: "fallback", controllerId: "fallback", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify({ ...request, width: 257 }) } }} onAction={() => {}} />);
      await waitFor(() => expect(view.container.querySelector("img")?.getAttribute("src")).toContain("exact"));
      expect(view.container.textContent).not.toContain(label);
    } finally { cleanup(); restore(); }
  }
});


it("offers the refined current picture and rejects a superseded refinement", async () => {
  await uiI18n.changeLanguage("en");
  const { viewport, shot, previewWidth } = fixture.sharpen;
  const coarse = "data:image/png;base64,AA==", sharp = "data:image/png;base64,AQ==", replacement = "data:image/png;base64,Ag==";
  const pending = Promise.withResolvers<{ dataUrl: string }>();
  const stages: AbortSignal[] = [];
  vi.stubGlobal("devicePixelRatio", 1);
  vi.spyOn(Element.prototype, "clientWidth", "get").mockReturnValue(viewport[0]!);
  vi.spyOn(Element.prototype, "clientHeight", "get").mockReturnValue(viewport[1]!);
  const restore = configureHostPorts({ iconRender: { render: (request, signal, _progress, options) => {
    if (options?.rasterPreview) return Promise.resolve({ dataUrl: request.camera.zoom === 1 ? coarse : replacement });
    stages.push(signal!);
    return pending.promise;
  } } });
  const scene = (zoom: number) => <div data-surface-session-instance-id="preview-consumer"><IconRenderHost node={{ type: "componentScene", surfaceId: "preview", controllerId: "preview", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify({ assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom }, width: shot[0], height: shot[1], format: "png" }) } }} onAction={() => {}} /></div>;
  try {
    const view = render(scene(1));
    const image = () => view.getByRole("img", { name: "Icon shot" });
    await waitFor(() => expect(image().getAttribute("src")).toBe(coarse));
    expect(drawnPictureV1("preview-consumer")).toBe("later");
    Object.defineProperty(image(), "naturalWidth", { configurable: true, value: previewWidth });
    act(() => { image().dispatchEvent(new Event("load")); });
    await waitFor(() => expect(stages).toHaveLength(1));
    expect(drawnPictureV1("preview-consumer")).toBe("later");
    view.rerender(scene(2));
    expect(image().getAttribute("src")).toBe(coarse);
    expect(drawnPictureV1("preview-consumer")).toBe("later");
    expect(stages[0]?.aborted).toBe(true);
    await act(async () => pending.resolve({ dataUrl: sharp }));
    await waitFor(() => expect(image().getAttribute("src")).toBe(replacement));
    Object.defineProperty(image(), "naturalWidth", { configurable: true, value: shot[0] });
    act(() => { image().dispatchEvent(new Event("load")); });
    await waitFor(() => expect([...drawnPictureV1("preview-consumer") as Uint8Array]).toEqual([2]));
  } finally { cleanup(); restore(); vi.restoreAllMocks(); vi.unstubAllGlobals(); }
});


it("offers the displayed refined raster to the picture consumer", async () => {
  await uiI18n.changeLanguage("en");
  const { viewport, shot, previewWidth } = fixture.sharpen;
  const coarse = "data:image/png;base64,AA==", sharp = "data:image/png;base64,AQ==";
  const pending = Promise.withResolvers<{ dataUrl: string }>();
  vi.stubGlobal("devicePixelRatio", 1);
  vi.spyOn(Element.prototype, "clientWidth", "get").mockReturnValue(viewport[0]!);
  vi.spyOn(Element.prototype, "clientHeight", "get").mockReturnValue(viewport[1]!);
  const restore = configureHostPorts({ iconRender: { render: (_request, _signal, _progress, options) => options?.rasterPreview ? Promise.resolve({ dataUrl: coarse }) : pending.promise } });
  try {
    const request = { assetUrl: "mesh://status", camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: 1 }, width: shot[0], height: shot[1], format: "png" };
    const view = render(<div data-surface-session-instance-id="refined-consumer"><IconRenderHost node={{ type: "componentScene", surfaceId: "refined", controllerId: "refined", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} /></div>);
    const image = () => view.getByRole("img", { name: "Icon shot" });
    await waitFor(() => expect(image().getAttribute("src")).toBe(coarse));
    expect(drawnPictureV1("refined-consumer")).toBe("later");
    Object.defineProperty(image(), "naturalWidth", { value: previewWidth });
    act(() => { image().dispatchEvent(new Event("load")); });
    await waitFor(() => expect(view.container.querySelector("progress")).not.toBeNull());
    expect(drawnPictureV1("refined-consumer")).toBe("later");
    await act(async () => pending.resolve({ dataUrl: sharp }));
    await waitFor(() => expect(image().getAttribute("src")).toBe(sharp));
    expect(drawnPictureV1("refined-consumer")).toBe("later");
    Object.defineProperty(image(), "naturalWidth", { value: shot[0] });
    act(() => { image().dispatchEvent(new Event("load")); });
    const pixels = [...new Uint8Array(await (await fetch(sharp)).arrayBuffer())];
    await waitFor(() => expect([...drawnPictureV1("refined-consumer") as Uint8Array]).toEqual(pixels));
  } finally { cleanup(); restore(); vi.restoreAllMocks(); vi.unstubAllGlobals(); }
});


it("ignores a late preview after the source and shot change", async () => {
  await uiI18n.changeLanguage("en");
  const pending = fixture.superseded.shots.map(() => Promise.withResolvers<{ dataUrl: string }>());
  const signals: AbortSignal[] = [];
  const received: IconRenderRequest[] = [];
  const validate = new Ajv({ strict: false }).compile(requestSchema);
  const restore = configureHostPorts({ iconRender: { render: (request, signal) => {
    received.push(request);
    signals.push(signal!);
    return pending[received.length - 1]!.promise;
  } } });
  const scene = (index: number) => {
    const shot = fixture.superseded.shots[index]!;
    const request = { assetUrl: shot.assetUrl, camera: { position: [0, -5, 0], target: [0, 0, 0], zoom: shot.zoom }, width: 256, height: 128, format: "svg" };
    expect(validate(request)).toBe(true);
    return <IconRenderHost node={{ type: "componentScene", surfaceId: "late-preview", controllerId: "late-preview", componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(request) } }} onAction={() => {}} />;
  };
  try {
    const view = render(scene(0));
    await waitFor(() => expect(received).toHaveLength(1));
    view.rerender(scene(1));
    await waitFor(() => expect(received).toHaveLength(2));
    expect(signals[0]?.aborted).toBe(true);
    expect(received.map(({ assetUrl, camera }) => ({ assetUrl, zoom: camera.zoom }))).toEqual(fixture.superseded.shots);
    await act(async () => pending[1]!.resolve({ dataUrl: fixture.superseded.results[1]! }));
    const image = () => view.getByRole("img", { name: "Icon shot" });
    await waitFor(() => expect(image().getAttribute("src")).toBe(fixture.superseded.results[1]));
    await act(async () => pending[0]!.resolve({ dataUrl: fixture.superseded.results[0]! }));
    expect(image().getAttribute("src")).toBe(fixture.superseded.results[1]);
  } finally { cleanup(); restore(); }
});
