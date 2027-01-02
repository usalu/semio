import controls from "../../../../🧪️tests/🎛️editor-controls/controls.json";
import type { BrowserInput } from "./🌐️browser/🟦️.tsx";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";

type TestSource = { readonly directory: string; readonly url: string };

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { MediaTransportHost, MediaTransportOwnerScope } = dependencies;
  const { afterEach, describe, expect, it, vi } = vitest;
  const [React, testing, { dirname, resolve }, { fileURLToPath }, { mediaTransportLabels }, { collectMediaTransportBytes }, { SEGMENTED_DOWNLOAD_CONTRACT }] = await Promise.all([
    import("react"),
    import("@semio-tech/ui-react/test"),
    import("node:path"),
    import("node:url"),
    import("@semio-tech/plugin-window-kits/media"),
    import("@semio-tech/framework-os/modules/renderer/engine/media/lifecycle"),
    import("../../../📤️SegmentedDownload/🟦️.ts"),
  ]);
  const { createElement } = React;
  const { cleanup, fireEvent, render, waitFor } = testing;
  const { default: fixture } = await import("../🧫️fixtures/♻️lifecycle/🔣️.json");
  void source;

  const handle = {
    app_instance_id: fixture.identity.instanceId,
    parent_document_id: fixture.identity.parentDocumentId,
    operation_id: 9n,
    base_revision: BigInt(fixture.identity.revision),
    generation: BigInt(fixture.identity.generation),
  };
  const props = (revision = fixture.identity.revision) => ({
    schemaVersion: 1,
    kind: fixture.media.kind,
    mediaType: fixture.media.mediaType,
    revision,
    durationMs: fixture.media.durationMs,
    positionMs: fixture.media.positionMs,
    selectionStartMs: fixture.media.selection[0],
    selectionEndMs: fixture.media.selection[1],
    locale: "en",
    labels: mediaTransportLabels("en"),
    resource: {
      kind: "artifact-media-export",
      controllerId: fixture.identity.controllerId,
      appInstanceId: fixture.identity.instanceId,
      parentDocumentId: fixture.identity.parentDocumentId,
      outputPort: fixture.identity.outputPort,
      variant: fixture.identity.variant,
      revision,
      generation: fixture.identity.generation,
    },
    capability: { status: "ready", reason: null },
    hostContentHeight: 240, trim: null,
  });
  /** 🎞️ The browser oracle admits only the two media kinds the transport host renders. */
  /** 🎞️ The browser oracle selects one closed millisecond interval. */
  const selectionPair = (value: readonly number[]): readonly [number, number] => { if (value.length !== 2) throw new Error(`The oracle fixture names ${value.length} selection bounds`); return [value[0]!, value[1]!]; };
  const mediaKind = (value: string): "audio" | "video" => { if (value === "audio" || value === "video") return value; throw new Error(`The oracle fixture names the media kind ${JSON.stringify(value)}`); };
  const status = (state: "running" | "complete" | "cancelled" | "failed", progress = 0n) => ({ handle, state, applied_progress: progress, checkpoint_available: false, descriptor: [1, 2, 3], mime_type: fixture.media.mediaType, total_bytes: BigInt(fixture.output.totalBytes), detail: state });
  const makePort = () => {
    const polls = [status("running", 1n), status("running", 2n), status("complete", 2n)];
    const chunks = fixture.output.chunks.map((data: number[], index: number) => ({ handle, data: Uint8Array.from(data), terminal: index === fixture.output.chunks.length - 1 }));
    return {
      submitMediaExport: vi.fn(async () => handle),
      pollMediaExport: vi.fn(async () => polls.shift() ?? status("complete", 2n)),
      cancelMediaExport: vi.fn(async () => {}),
      takeMediaExportChunk: vi.fn(async () => chunks.shift() ?? { handle, data: new Uint8Array(), terminal: true }),
    };
  };
  const mount = (port: ReturnType<typeof makePort>, value: unknown = props()) => render(
    createElement(MediaTransportOwnerScope, { owner: { instanceId: fixture.identity.instanceId, controllerId: fixture.identity.controllerId, windowId: fixture.identity.windowId, port } },
      createElement(MediaTransportHost, { value, nodeId: 7, nodeKey: "media.transport" })),
  );

  describe("🎬️ MediaTransportHost lifecycle", () => {
    afterEach(() => {
      cleanup();
      vi.restoreAllMocks();
    });

    it("validates the language-neutral bounded lifecycle", () => {
      expect(fixture.output.chunks.reduce((total: number, chunk: number[]) => total + chunk.length, 0)).toBe(fixture.output.totalBytes);
      expect(fixture.requirements.maximumTotalBytes).toBe(SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes);
      expect(fixture.requirements.maximumPages).toBe(SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks);
    });

    it("drains completed output before reporting a MIME refusal and never cancels an already-complete owner", async () => {
      const port = makePort();
      port.pollMediaExport.mockReset();
      port.pollMediaExport.mockResolvedValue({ ...status("complete"), mime_type: "application/schema" });
      await expect(collectMediaTransportBytes({ instanceId: fixture.identity.instanceId, parentDocumentId: fixture.identity.parentDocumentId, revision: BigInt(fixture.identity.revision), generation: BigInt(fixture.identity.generation), mediaType: fixture.media.mediaType, port, cancelled: () => false, progress: () => {} })).rejects.toThrow("media-export.media-type");
      expect(port.takeMediaExportChunk).toHaveBeenCalledTimes(fixture.output.chunks.length);
      expect(port.cancelMediaExport).not.toHaveBeenCalled();
    });

    it("accepts an exact zero-byte terminal and cancels a nonterminal empty page", async () => {
      const zeroPort = makePort();
      zeroPort.pollMediaExport.mockReset();
      zeroPort.pollMediaExport.mockResolvedValue({ ...status("complete"), total_bytes: 0n });
      zeroPort.takeMediaExportChunk.mockReset();
      zeroPort.takeMediaExportChunk.mockResolvedValue({ handle, data: new Uint8Array(), terminal: true });
      await expect(collectMediaTransportBytes({ instanceId: fixture.identity.instanceId, parentDocumentId: fixture.identity.parentDocumentId, revision: BigInt(fixture.identity.revision), generation: BigInt(fixture.identity.generation), mediaType: fixture.media.mediaType, port: zeroPort, cancelled: () => false, progress: () => {} })).resolves.toEqual({ chunks: [], mediaType: fixture.media.mediaType, descriptor: [1, 2, 3] });
      const emptyPort = makePort();
      emptyPort.pollMediaExport.mockReset();
      emptyPort.pollMediaExport.mockResolvedValue({ ...status("complete"), total_bytes: 0n });
      emptyPort.takeMediaExportChunk.mockReset();
      emptyPort.takeMediaExportChunk.mockResolvedValueOnce({ handle, data: new Uint8Array(), terminal: false }).mockResolvedValueOnce({ handle, data: new Uint8Array(), terminal: true });
      await expect(collectMediaTransportBytes({ instanceId: fixture.identity.instanceId, parentDocumentId: fixture.identity.parentDocumentId, revision: BigInt(fixture.identity.revision), generation: BigInt(fixture.identity.generation), mediaType: fixture.media.mediaType, port: emptyPort, cancelled: () => false, progress: () => {} })).rejects.toThrow("media-export.empty-page");
      expect(emptyPort.takeMediaExportChunk).toHaveBeenCalledTimes(1);
      expect(emptyPort.cancelMediaExport).toHaveBeenCalledExactlyOnceWith(fixture.identity.instanceId, handle);
    });

    it("submits the exact document revision, advances one bounded turn, drains bytes and never autoplays", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
      const createUrl = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-42");
      vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
      const port = makePort();
      const view = mount(port);
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      expect(port.submitMediaExport).toHaveBeenCalledWith(fixture.identity.instanceId, fixture.identity.outputPort, fixture.identity.parentDocumentId, BigInt(fixture.identity.revision), fixture.identity.variant);
      expect(port.pollMediaExport).toHaveBeenCalledTimes(fixture.running.progress.length + 1);
      expect(port.takeMediaExportChunk).toHaveBeenCalledTimes(fixture.output.chunks.length);
      expect(createUrl).toHaveBeenCalledTimes(1);
      const media = view.container.querySelector("audio")!;
      const sliders = [...view.container.querySelectorAll('input[type="range"], [role="slider"]')];
      expect(sliders).toHaveLength(controls.transport.sliders);
      for (const slider of sliders) expect(slider.closest("[data-media-controls][data-shared-border-frame]")).not.toBeNull();
      expect(media.autoplay).toBe(fixture.requirements.autoplay);
      expect(play).not.toHaveBeenCalled();
      expect(view.getByRole("button", { name: "Play" })).not.toBeNull();
      expect(view.getByRole("slider", { name: "Seek" })).not.toBeNull();
      expect(view.getByRole("slider", { name: "Selection start" })).not.toBeNull();
      expect(view.getByRole("slider", { name: "Selection end" })).not.toBeNull();
      fireEvent.click(view.getByRole("button", { name: "Play" }));
      expect(play).toHaveBeenCalledTimes(1);
    });

    it("cancels the exact generation and resets source ownership when its revision changes", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-42");
      const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
      const port = makePort();
      const view = mount(port);
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      const replacement = { ...props("43"), resource: { ...props("43").resource, generation: "4" } };
      view.rerender(createElement(MediaTransportOwnerScope, { owner: { instanceId: fixture.identity.instanceId, controllerId: fixture.identity.controllerId, windowId: fixture.identity.windowId, port } }, createElement(MediaTransportHost, { value: replacement, nodeId: 7, nodeKey: "media.transport" })));
      await waitFor(() => expect(revoke).toHaveBeenCalledWith("blob:media-42"));
      expect(view.container.querySelector("audio")).toBeNull();
    });

    it("isolates pending playback, selection and handled keys when the same media moves to another window", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValueOnce("blob:first").mockReturnValueOnce("blob:second");
      const playback = Promise.withResolvers<void>();
      vi.spyOn(HTMLMediaElement.prototype, "play").mockReturnValue(playback.promise);
      const value = props();
      const parentKey = vi.fn();
      const window = (windowId: string) => createElement("div", { onKeyDown: parentKey },
        createElement(MediaTransportOwnerScope, { owner: { instanceId: fixture.identity.instanceId, controllerId: fixture.identity.controllerId, windowId, port: makePort() } },
          createElement(MediaTransportHost, { value, nodeId: 7, nodeKey: "media.transport" })));
      const view = render(window(fixture.identity.windowId));
      const start = () => view.getByRole("slider", { name: "Selection start" }) as HTMLInputElement;
      await waitFor(() => expect(start().value).toBe(String(fixture.media.selection[0])));
      fireEvent.change(start(), { target: { value: "150" } });
      expect(start().value).toBe("150");
      fireEvent.keyDown(view.container.querySelector('[data-media-state="ready"]')!, { key: " " });
      expect(parentKey).not.toHaveBeenCalled();
      view.rerender(window(controls.transport.owner));
      await waitFor(() => expect(view.container.querySelector("audio")?.getAttribute("src")).toBe("blob:second"));
      await React.act(async () => { playback.reject(new Error("previous playback")); });
      expect(start().value).toBe(String(fixture.media.selection[0]));
      expect(start().closest("[data-media-window]")?.getAttribute("data-media-window")).toBe(controls.transport.owner);
    });

    it("serializes unmount cancellation after the in-flight poll and cancels the exact handle", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      let releasePoll: ((value: ReturnType<typeof status>) => void) | null = null;
      const port = makePort();
      port.pollMediaExport.mockImplementationOnce(() => new Promise((resolve) => { releasePoll = resolve; }));
      const view = mount(port);
      await waitFor(() => expect(port.pollMediaExport).toHaveBeenCalledWith(fixture.identity.instanceId, handle));
      view.unmount();
      releasePoll!(status("running", 1n));
      await waitFor(() => expect(port.cancelMediaExport).toHaveBeenCalledWith(fixture.identity.instanceId, handle));
      expect(port.cancelMediaExport).toHaveBeenCalledTimes(1);
    });

    it("shows localized mm:ss.mmm with spoken value text and raises transport keys only inside the media window", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-keys");
      const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
      const view = mount(makePort(), { ...props(), locale: "de", labels: mediaTransportLabels("de"), durationMs: 200_000, positionMs: 65_007 });
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      const window = view.container.querySelector('[data-media-state="ready"]') as HTMLElement;
      const position = view.container.querySelector("output")!;
      expect(position.textContent).toBe("1:05,007");
      expect(position.getAttribute("aria-valuetext")).toBe("1 Minute 5,007 Sekunden");
      expect(window.getAttribute("aria-keyshortcuts")).toContain("ArrowRight");
      fireEvent.keyDown(window, { key: " ", isComposing: true });
      expect(play).not.toHaveBeenCalled();
      fireEvent.keyDown(window, { key: " " });
      expect(play).toHaveBeenCalledTimes(1);
      const media = view.container.querySelector("audio")!;
      media.currentTime = 1;
      fireEvent.keyDown(window, { key: "ArrowRight" });
      expect(media.currentTime).toBeCloseTo(6, 3);
      fireEvent.keyDown(view.getByRole("button", { name: /Wiedergabe|Pause/ }), { key: " " });
      expect(play).toHaveBeenCalledTimes(1);
    });

    it("dispatches the declared range cut through the owner's action path and nothing else", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-cut");
      const apply = vi.fn();
      const trim = { actionId: "cut-frames", revision: "ab".repeat(32), unit: "frame", unitsPerSecondNumerator: 1000, unitsPerSecondDenominator: 1, totalUnits: 1_000_000 };
      const [start, end] = fixture.media.selection as [number, number];
      const view = render(createElement(MediaTransportOwnerScope, { owner: { instanceId: fixture.identity.instanceId, controllerId: fixture.identity.controllerId, windowId: fixture.identity.windowId, port: makePort(), apply } },
        createElement(MediaTransportHost, { value: { ...props(), trim }, nodeId: 7, nodeKey: "media.transport" })));
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      fireEvent.click(view.getByRole("button", { name: "Cut selection" }));
      expect(apply).toHaveBeenCalledTimes(1);
      expect(apply).toHaveBeenCalledWith("cut-frames", { revision: trim.revision, value: `${start}-${end}` });
    });

    it("validates optional keep labels against the shared schema", async () => {
      const { default: Ajv2020 } = await import("ajv/dist/2020");
      const { default: schema } = await import("../../../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/🔣️.json");
      const { default: cases } = await import("../../../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/keep-label.fixture.json");
      const { parseMediaTransportProps } = await import("@semio-tech/plugin-window-kits/media");
      const validate = new Ajv2020({ strict: true }).compile(schema);
      for (const { value, valid } of [...cases.cases, { value: "a".repeat(128), valid: true }, { value: "a".repeat(129), valid: false }]) {
        const candidate = { ...props(), keepArtifact: value };
        expect(validate(candidate), JSON.stringify(validate.errors)).toBe(valid);
        if (valid) expect(parseMediaTransportProps(candidate).keepArtifact).toBe(value);
        else expect(() => parseMediaTransportProps(candidate)).toThrow();
      }
    });

    it("offers catalog keep only when the owner supports it and dispatches the selected resource", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-keep");
      const apply = vi.fn(), value = { ...props(), keepArtifact: "Keep output" };
      const owner = { instanceId: fixture.identity.instanceId, controllerId: fixture.identity.controllerId, windowId: fixture.identity.windowId, port: makePort(), apply, canKeepArtifact: true };
      const view = render(createElement(MediaTransportOwnerScope, { owner }, createElement(MediaTransportHost, { value, nodeId: 7, nodeKey: "media.transport" })));
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      fireEvent.click(view.getByRole("button", { name: "Keep output" }));
      expect(apply).toHaveBeenCalledWith("keepPlaybackArtifact", { windowId: fixture.identity.windowId, parentDocumentId: fixture.identity.parentDocumentId, revision: fixture.identity.revision, generation: fixture.identity.generation, variant: fixture.identity.variant });
      view.rerender(createElement(MediaTransportOwnerScope, { owner: { ...owner, canKeepArtifact: false } }, createElement(MediaTransportHost, { value, nodeId: 7, nodeKey: "media.transport" })));
      expect(view.queryByRole("button", { name: "Keep output" })).toBeNull();
    });

    it("offers no cut without a declared trim or without an owner action path", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-nocut");
      const view = mount(makePort());
      await waitFor(() => expect(view.container.querySelector('[data-media-state="ready"]')).not.toBeNull());
      expect(view.container.querySelector('button[aria-label="Cut selection"]')).toBeNull();
    });

    it("leaves the loading state for an explicit cancelled state after the user cancels", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      const port = makePort();
      port.pollMediaExport.mockImplementation(async () => status("running", 1n));
      const view = mount(port);
      await waitFor(() => expect(view.getByRole("button", { name: "Cancel" })).not.toBeNull());
      fireEvent.click(view.getByRole("button", { name: "Cancel" }));
      await waitFor(() => expect(view.container.querySelector('[data-media-state="cancelled"]')).not.toBeNull());
      expect(view.container.querySelector('[data-media-state="loading"]')).toBeNull();
      expect(view.container.querySelector("progress")).toBeNull();
    });

    it("restores keyboard focus through cancellation, retry and a fresh completed preview", async () => {
      vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
      vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
      vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:media-retry");
      vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
      const port = makePort();
      let releasePoll: ((value: ReturnType<typeof status>) => void) | null = null;
      port.pollMediaExport.mockResolvedValueOnce(status("running", 1n));
      port.pollMediaExport.mockImplementationOnce(() => new Promise((resolve) => { releasePoll = resolve; }));
      const view = mount(port);
      await waitFor(() => expect(releasePoll).not.toBeNull());
      const cancel = view.getByRole("button", { name: "Cancel" });
      cancel.focus();
      fireEvent.click(cancel);
      expect(view.queryByRole("button", { name: "Retry" })).toBeNull();
      await React.act(async () => { releasePoll!(status("running", 1n)); });
      await waitFor(() => expect(view.getByRole("button", { name: "Retry" })).toBe(document.activeElement));
      expect(port.cancelMediaExport).toHaveBeenCalledExactlyOnceWith(fixture.identity.instanceId, handle);
      fireEvent.click(view.getByRole("button", { name: "Retry" }));
      await waitFor(() => expect(view.getByRole("button", { name: "Play" })).toBe(document.activeElement));
      expect(port.submitMediaExport).toHaveBeenCalledTimes(2);
    });

    it("refuses a stale app/controller owner before any export bytes are requested", async () => {
      const port = makePort();
      const invalid = { ...props(), resource: { ...props().resource, appInstanceId: fixture.identity.instanceId + 1 } };
      const view = mount(port, invalid);
      await waitFor(() => expect(view.container.querySelector('[data-media-state="failed"]')?.textContent).toContain("owner-mismatch"));
      expect(port.submitMediaExport).not.toHaveBeenCalled();
    });

    it("exposes the mounted native media and two-ended selection controls in Chromium", async () => {
      vi.stubGlobal("TextEncoder", class {
        encode(value = ""): Uint8Array { return Uint8Array.from(Buffer.from(value)); }
      });
      const { build } = await import("esbuild");
      const bundle = await build({ entryPoints: [resolve(dirname(fileURLToPath(source.url)), "🌐️browser/🟦️.tsx")], bundle: true, format: "iife", platform: "browser", target: "chrome120", write: false, logLevel: "silent", loader: { ".css": "empty" }, define: { "import.meta.vitest": "undefined" } });
      const browser = await launchChromium();
      try {
        const page = await browser.newPage();
        await page.setContent('<div id="root"></div>');
        await page.addScriptTag({ content: bundle.outputFiles[0]!.text });
        const outputPort = fixture.identity.outputPort;
        if (outputPort !== "playback:out") throw new Error(`The oracle fixture names the output port ${JSON.stringify(outputPort)}, not playback:out`);
        await page.evaluate((input) => window.mountMediaTransportOracle(input), { ...fixture, identity: { ...fixture.identity, outputPort: "playback:out" as const }, media: { ...fixture.media, kind: mediaKind(fixture.media.kind), selection: selectionPair(fixture.media.selection) } });
        await page.waitForFunction(() => (document.querySelector("audio")?.readyState ?? 0) >= 1);
        const observed = await page.locator('[data-media-state="ready"]').evaluate((host) => {
          const media = host.querySelector("audio,video") as HTMLMediaElement | null;
          const sliders = [...host.querySelectorAll<HTMLInputElement>('input[type="range"]')];
          return {
            tag: media?.tagName,
            autoplay: media?.autoplay,
            paused: media?.paused,
            labels: sliders.map((slider) => slider.getAttribute("aria-label")),
            ranges: sliders.map((slider) => [slider.min, slider.max, slider.value]),
            window: host.getAttribute("data-media-window"),
          };
        });
        expect(observed).toEqual({ tag: "AUDIO", autoplay: false, paused: true, labels: ["Seek", "Selection start", "Selection end"], ranges: [["0", "1000", "250"], ["0", "899", "100"], ["101", "1000", "900"]], window: fixture.identity.windowId });
        const decoded = await page.evaluate(() => { const audio = document.querySelector("audio")!;  return { duration: audio.duration, position: audio.currentTime }; });
        expect(decoded).toEqual({ duration: 1, position: 0.25 });
        expect(await page.evaluate(() => window.mediaTransportCalls)).toEqual([
          `submit:${fixture.identity.instanceId}:${fixture.identity.outputPort}:${fixture.identity.parentDocumentId}:${fixture.identity.revision}`,
          "poll:0", "poll:1", "poll:2", "chunk:0", "chunk:1",
        ]);
      } finally {
        await browser.close();
      }
    }, 60_000);
  });
}

if (import.meta.vitest) {
  const dependencies = { ...(await import("../../🟦️.tsx")), ...(await import("../../🔗️owner-scope/🟦️.tsx")) };
  await registerTests1(import.meta.vitest, dependencies, { directory: import.meta.dir, url: import.meta.url });
}
