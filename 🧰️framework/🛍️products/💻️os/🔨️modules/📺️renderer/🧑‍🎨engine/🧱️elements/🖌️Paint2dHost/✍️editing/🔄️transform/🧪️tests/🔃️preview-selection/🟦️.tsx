// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import sharp from "sharp";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay, useTransformPreview } from "../../🟦️.tsx";
import { REMAINDER_KEY, type TransformPreview } from "../../🟦️.ts";
import fixture from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("updates the remainder when selected coverage changes without moving its bounds", async () => {
  const { width, height, pixel } = fixture.image;
  const pixels = (count: number) => Uint8ClampedArray.from(Array.from({ length: count }, () => pixel).flat());
  const png = await sharp(Buffer.from(pixels(width * height)), { raw: { width, height, channels: 4 } }).png().toBuffer();
  const drawn = new WeakMap<HTMLCanvasElement, { data: Uint8ClampedArray; width: number; height: number }>();
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.stubGlobal("createImageBitmap", async () => ({ width, height, close() {} }));
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (this: HTMLCanvasElement) {
    if (this.isConnected) return null;
    return {
      drawImage() {},
      getImageData(_x: number, _y: number, w: number, h: number) { return { data: pixels(w * h), width: w, height: h }; },
      putImageData: (image: ImageData) => { drawn.set(this, image); },
    } as never;
  });
  vi.spyOn(HTMLCanvasElement.prototype, "toBlob").mockImplementation(function (this: HTMLCanvasElement, callback: BlobCallback) {
    const image = drawn.get(this)!;
    void sharp(Buffer.from(image.data), { raw: { width: image.width, height: image.height, channels: 4 } }).png().toBuffer()
      .then(bytes => callback({ arrayBuffer: async () => Uint8Array.from(bytes).buffer } as Blob));
  });
  const container = createRef<HTMLDivElement>();
  const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
  const previews: Uint8Array[] = [];
  const onPreview = ({ punched }: TransformPreview) => { if (punched) previews.push(punched.png); };
  const documentJson = JSON.stringify({ layers: [{ id: "p", name: "Layer", kind: "pixel", width, height, imageKey: "a" }] });
  const assetsJson = JSON.stringify({ a: { digest: "p", mime: "image/png", width, height, data: png.toString("base64") } });
  const scene = (coverage: number) => <div ref={container}><TransformOverlay tool="transformFree" documentJson={documentJson} assetsJson={assetsJson} assetExtentsJson={JSON.stringify({ a: { width, height } })} selectionJson='["p"]'
    pixelSelectionJson={JSON.stringify({ layerId: "p", target: "pixels", width, height, spans: [{ start: 0, length: width * height, coverage }] })}
    paintTarget="pixels" camera={camera} container={container} dispatch={() => {}} onWheel={() => {}} onPreview={onPreview} autoSelect={false} pick={() => null} /></div>;
  const view = render(scene(fixture.coverage[0]!));
  fireEvent.keyDown(view.getByRole("application", { name: "Free Transform" }), { key: "ArrowRight" });
  await waitFor(() => expect(previews.length).toBeGreaterThan(0));
  const first = previews.length;
  view.rerender(scene(fixture.coverage[1]!));
  await act(async () => {});
  await waitFor(() => expect(previews.length).toBeGreaterThan(first));
  const alphas = async (bytes: Uint8Array) => [...await sharp(Buffer.from(bytes)).raw().toBuffer()].filter((_, index) => index % 4 === 3);
  expect(await alphas(previews[first - 1]!)).toEqual(Array(width * height).fill(fixture.remainderAlpha[0]));
  expect(await alphas(previews.at(-1)!)).toEqual(Array(width * height).fill(fixture.remainderAlpha[1]));
});

for (const otherOwner of [false, true]) {
  it(otherOwner ? "one preview cannot release another preview's pending image" : "retires a preview decode that never becomes ready and preserves its source", () => {
    const frames = new Map<number, FrameRequestCallback>();
    let frameId = 0;
    vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++frameId, callback); return frameId; });
    vi.stubGlobal("cancelAnimationFrame", (id: number) => { frames.delete(id); });
    const doc = '{"layers":[{"id":"p","kind":"pixel","imageKey":"base"}]}';
    const synced = { current: null };
    const upload = vi.fn(), release = vi.fn(), publish = vi.fn();
    const session = { current: {
      uploadRasterImageKey: upload, releaseRasterImageKey: release, syncDocumentJson: publish,
      holdsRasterImageKey: () => false, renderFrame: () => {},
    } };
    let preview!: (value: TransformPreview) => void, other!: (value: TransformPreview) => void;
    function PreviewHost() {
      preview = useTransformPreview(session, doc, synced);
      other = useTransformPreview(session, doc, synced);
      return null;
    }
    const mounted = render(<PreviewHost />);
    act(() => preview({ hidden: [], punched: { layerId: "p", png: Uint8Array.of(1) } }));
    expect(upload).toHaveBeenCalledOnce();
    if (otherOwner) {
      act(() => other({ hidden: [], punched: null }));
      expect(release).not.toHaveBeenCalled();
      expect(publish).not.toHaveBeenCalled();
      mounted.unmount();
      expect(frames.size).toBe(0);
      return;
    }
    act(() => {
      for (let turn = 0; turn < fixture.decodeTurns; turn++) {
        const current = [...frames.values()];
        frames.clear();
        current.forEach(frame => frame(performance.now()));
      }
    });
    expect(frames.size).toBe(0);
    expect(publish).toHaveBeenCalledExactlyOnceWith(doc);
    expect(release).toHaveBeenCalledExactlyOnceWith(REMAINDER_KEY);
  });
}
