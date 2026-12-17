// #region 🧲️Header
/** 🎮️ A missing or refused graphics device reaches the user as one typed `gpu.unavailable` fault with an English and a German text, from all three puzzle viewer hosts: the board host (no `navigator.gpu`, null adapter, adapter refusal), and the world host that carries the 3D and 5D viewers (no graphics context). */
// #endregion 🧲️Header

import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { Component, createElement, type ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SemioFaultError, type UiComponentSceneNode } from "@semio-tech/framework";
import { Board2dHost } from "../../../🖥️Board2dHost/🟦️.tsx";
import { BoardSessionFactoryContext, createBoardPeerScope } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import { ShellFaultBoundary } from "../../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import fixture from "../🧫️fixtures/🎮️gpu-unavailable/🔣️.json";
import { GPU_UNAVAILABLE_FAULT_CODE, gpuFailureOfV1, gpuUnavailableTextV1, probeGpuAvailabilityV1 } from "../../🏷️labels/🎮️gpu-unavailable/🟦️.ts";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

const gpuOf = (kind: string | null) => kind === null ? undefined : kind === "adapter" ? { requestAdapter: async () => ({}) } : kind === "null-adapter" ? { requestAdapter: async () => null } : { requestAdapter: async () => { throw new Error("blocked"); } };

describe("🎮️ gpu availability probe", () => {
  it.each(fixture.probe)("probe $gpu gives $code", async ({ gpu, code }) => { expect((await probeGpuAvailabilityV1(gpuOf(gpu)))?.code ?? null).toBe(code); });
});

describe("🎮️ failure classification", () => {
  it.each(fixture.classified)("classifies %s", (message) => {
    const fault = gpuFailureOfV1(new Error(message));
    expect(fault?.code).toBe(fixture.code);
    expect(fault?.code).toBe(GPU_UNAVAILABLE_FAULT_CODE);
    expect(fault?.message).toBe(message);
  });
  it.each(fixture.unclassified)("leaves %j alone", (message) => { expect(gpuFailureOfV1(new Error(message))).toBeNull(); });
});

describe("🎮️ texts", () => {
  it.each(["en", "de"] as const)("has the fixture text in %s", (locale) => {
    const text = gpuUnavailableTextV1(locale);
    expect(text.title).toBe(fixture.texts[locale].title);
    expect(text.advice).toContain(fixture.texts[locale].adviceMentions);
    expect(text.advice.length).toBeGreaterThan(20);
  });
  it("shows both languages while no language is selected", () => {
    const both = gpuUnavailableTextV1("");
    expect(both.title).toContain(fixture.texts.en.title);
    expect(both.title).toContain(fixture.texts.de.title);
  });
});

class Plain extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) { return { error }; }
  render() { return this.state.error ? createElement("div", { "data-plain": this.state.error.message }) : this.props.children; }
}

describe("🎮️ hosts", () => {
  it("renders the typed notice from the board host when the session cannot start", async () => {
    vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
    const factory = { pluginId: "test", appId: "test", instanceId: 1, create: async () => { throw new Error("no WebGPU adapter"); }, scope: createBoardPeerScope() };
    const node = { type: "componentScene", controllerId: "controller", surfaceId: "surface", componentKind: "board-2d", board2d: { snapshotJson: JSON.stringify({ nodes: [], edges: [], cameraJson: "{}" }) } } as unknown as UiComponentSceneNode;
    const view = render(createElement(Plain, { children: createElement(BoardSessionFactoryContext.Provider, { value: factory }, createElement(Board2dHost, { node, dispatch: () => {} } as never)) }));
    await act(async () => { await Promise.resolve(); await Promise.resolve(); });
    const notice = view.container.querySelector("[data-fault-code]");
    expect(notice?.getAttribute("data-fault-code")).toBe(GPU_UNAVAILABLE_FAULT_CODE);
    expect(view.container.querySelector("[data-plain]")).toBeNull();
    expect(notice?.textContent).toContain("no WebGPU adapter");
  });

  it("renders the typed notice from the fault boundary for a world host that has no graphics context", () => {
    const Broken = () => { throw new Error("Error creating WebGL context."); };
    vi.spyOn(console, "error").mockImplementation(() => {});
    const view = render(createElement(ShellFaultBoundary, { boundaryId: "world", fallbackLabel: "Render error" as never, children: createElement(Broken) }));
    const notice = view.container.querySelector("[data-fault-code]");
    expect(notice?.getAttribute("data-fault-code")).toBe(GPU_UNAVAILABLE_FAULT_CODE);
    expect(notice?.textContent).toContain("Error creating WebGL context.");
  });

  it("keeps rendering other faults as before", () => {
    const Broken = () => { throw new SemioFaultError({ origin: "app", code: "x.y", severity: "error", message: "other", scope: {}, retryable: false }); };
    vi.spyOn(console, "error").mockImplementation(() => {});
    const view = render(createElement(ShellFaultBoundary, { boundaryId: "world", fallbackLabel: "Render error" as never, children: createElement(Broken) }));
    expect(view.container.querySelector("[data-fault-code]")).toBeNull();
    expect(view.container.textContent).toContain("other");
  });
});
