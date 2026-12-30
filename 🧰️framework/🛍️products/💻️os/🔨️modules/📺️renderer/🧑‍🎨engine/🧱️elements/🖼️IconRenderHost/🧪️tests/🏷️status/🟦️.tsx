// @vitest-environment jsdom

import Ajv2020 from "ajv/dist/2020.js";
import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { configureHostPorts, uiI18n, type IconRenderRequest } from "@semio-tech/ui-react";
import { afterEach, expect, it } from "vitest";
import { IconRenderHost } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🏷️status/🔣️.json";
import drawingFixture from "../🧫️fixtures/📤️svg-export/🔣️.json";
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
        const request = { assetUrl: "mesh://status", camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 1 }, width: 256, height: 128, format: "png" };
        const view = render(<IconRenderHost node={{ type: "componentScene", surfaceId: "status-test", controllerId: "status-test", componentKind: "icon-render", ...(sample.request ? { iconRender: { requestJson: JSON.stringify(request) } } : {}) }} onAction={() => {}} />);
        if (sample.state === "ready") {
          await waitFor(() => expect(view.container.querySelector("img")).not.toBeNull());
          for (const label of Object.values(pack.labels).filter(Boolean)) expect(view.container.textContent).not.toContain(label!);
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
