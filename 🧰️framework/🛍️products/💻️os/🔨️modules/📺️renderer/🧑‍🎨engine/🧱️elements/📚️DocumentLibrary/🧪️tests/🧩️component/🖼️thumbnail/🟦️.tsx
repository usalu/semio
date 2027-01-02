/** 🧪️ A saved document gets a small picture: bounded, one at a time, once per revision, cancellable. */
import { describe, expect, it, vi } from "vitest";
import { act, render } from "@semio-tech/ui-react/test";
import { Blob as PlatformBlob } from "node:buffer";
import { DocumentThumbnailRowV1, thumbnailVisibilityV1 } from "../../../🖼️thumbnail/📇️row/🟦️.tsx";
import previewScroll from "../../🧫️fixtures/preview-scroll-budget.json" with { type: "json" };
import { PNG } from "pngjs";
import { SemioFaultError } from "@semio-tech/framework";
import { createThumbnailKeeperV1, pictureOutputV1, THUMBNAIL_POLICY_V1, thumbnailV1, type PicturePainterV1, type ThumbnailPortsV1 } from "../../../🖼️thumbnail/🟦️.ts";
import { paintPictureV1 } from "../../../🖼️thumbnail/🎨️paint/🟦️.ts";
import { offerDrawnPictureV1 } from "../../../../🖼️IconRenderHost/🖨️drawn-picture/🟦️.ts";
import { createDocumentPictureTrackerV1 } from "../../../🖼️thumbnail/🌐️browser/🟦️.ts";
import fixtures from "../../🧫️fixtures/🖼️thumbnail/🔣️.json" with { type: "json" };

const signal = new AbortController().signal;
const bytes = (text: string) => new TextEncoder().encode(text);
const picture = bytes(fixtures.pictures[0]!.svg!);

describe("pictureOutputV1", () => {
  it.each(fixtures.ports)("$name", ({ ports, output }) => {
    expect(pictureOutputV1({ io: { ports } } as never)).toEqual(output);
  });
});

describe("browser thumbnail tracking", () => {
  it.each(fixtures.ports)("$name opens the thumbnail store only when a picture is offered", async ({ ports, output }) => {
    const unpicturedRevision = vi.fn(async () => null), savedSnapshot = vi.fn();
    const openStore = vi.fn(async () => ({ unpicturedRevision, savedSnapshot, setThumbnailForHead: vi.fn(), subscribe: vi.fn() } as never));
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: "workbook" }), captureRevision: vi.fn() }, openStore);
    track("workbook", { instanceId: 7, app: { id: "editor", io: { ports } } as never, handle: { exportAppMedia: vi.fn() } as never });
    if (output === null) {
      expect(openStore).not.toHaveBeenCalled();
      expect(unpicturedRevision).not.toHaveBeenCalled();
    } else {
      await vi.waitFor(() => expect(unpicturedRevision).toHaveBeenCalledWith("workbook"));
      expect(openStore).toHaveBeenCalledTimes(1);
      expect(unpicturedRevision).toHaveBeenCalledTimes(1);
      expect(savedSnapshot).not.toHaveBeenCalled();
    }
  });
});

describe("a document that is left", () => {
  it("preserves the stored thumbnail without an active proof", async () => {
    const head = { revision: 3 };
    const store = { unpicturedRevision: async () => head.revision, savedSnapshot: vi.fn(async () => ({ head })), setThumbnailForHead: vi.fn(), subscribe: vi.fn() };
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: "house" }), captureRevision: vi.fn(async () => () => true) }, async () => store as never, vi.fn());
    const app = { id: "editor", io: { ports: fixtures.ports.find(row => row.output !== null)!.ports } } as never, handle = { exportAppMedia: vi.fn() } as never;
    const withdraw = offerDrawnPictureV1("7", "icon", `data:image/svg+xml,${encodeURIComponent(fixtures.pictures[0]!.svg!)}`);
    track("house", { instanceId: 7, app, handle });
    track("empty", null);
    withdraw();
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(store.setThumbnailForHead).not.toHaveBeenCalled();
  });
});

describe("refused picture export", () => {
  it.each(fixtures.exportFailures)("$name", async ({ refusal, exports, reports }) => {
    vi.useFakeTimers();
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const failure = refusal ? new SemioFaultError(refusal as never) : new Error("channel closed");
    const exportAppMedia = vi.fn(async () => { throw failure; });
    const store = { unpicturedRevision: async () => 1, savedSnapshot: vi.fn(async () => ({ head: { revision: 1 } })), setThumbnailForHead: vi.fn(), subscribe: vi.fn() };
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: "workbook" }), captureRevision: vi.fn(async () => () => true) }, async () => store as never);
    track("workbook", { instanceId: 7, app: { id: "editor", io: { ports: fixtures.ports.find(row => row.output !== null)!.ports } } as never, handle: { exportAppMedia } as never });
    await vi.advanceTimersByTimeAsync((THUMBNAIL_POLICY_V1.settleMilliseconds + THUMBNAIL_POLICY_V1.idleTimeoutMilliseconds) * (THUMBNAIL_POLICY_V1.attempts + 1));
    expect([exportAppMedia.mock.calls.length, warn.mock.calls.length, store.setThumbnailForHead.mock.calls.length]).toEqual([exports, reports, 0]);
    warn.mockRestore();
    vi.useRealTimers();
  });
});

describe("thumbnailV1", () => {
  it.each(fixtures.pictures)("$name", async (row) => {
    const paint = vi.fn<PicturePainterV1>(async () => new Uint8Array(8));
    expect((await thumbnailV1(bytes(row.svg), paint, signal)) === null).toBe(row.size === null);
    if (row.size === null) return expect(paint).not.toHaveBeenCalled();
    const [given, size] = paint.mock.calls[0]!;
    expect([size.width, size.height]).toEqual(row.size);
    const root = new DOMParser().parseFromString(new TextDecoder().decode(given.bytes), "image/svg+xml").documentElement;
    expect([root.nodeName, root.getAttribute("width"), root.getAttribute("height"), root.getAttribute("viewBox")]).toEqual(["svg", String(row.size[0]), String(row.size[1]), row.viewBox]);
  });

  it.each(fixtures.rasters)("$name", async ({width, height, size}) => {
    const png = PNG.sync.write(new PNG({width: 64, height: 32}));
    const independent = PNG.sync.read(png);
    if (size === null) {
      png.writeUInt32BE(width, 16);
      png.writeUInt32BE(height, 20);
    } else {
      expect([independent.width, independent.height]).toEqual([width, height]);
    }
    const paint = vi.fn<PicturePainterV1>(async () => new Uint8Array(8));
    const result = await thumbnailV1(png, paint, signal);
    if (size === null) {
      expect(result).toBeNull();
      expect(paint).not.toHaveBeenCalled();
      return;
    }
    expect(result).not.toBeNull();
    const [image, bounds] = paint.mock.calls[0]!;
    expect(image.type).toBe("image/png");
    expect([bounds.width, bounds.height]).toEqual(size);
  });

  it("tries the smaller edge, then gives up", async () => {
    const paint = vi.fn<PicturePainterV1>(async () => new Uint8Array(THUMBNAIL_POLICY_V1.maximumBytes + 1));
    expect(await thumbnailV1(picture, paint, signal)).toBeNull();
    expect(paint.mock.calls.map(([, size]) => size.width)).toEqual([THUMBNAIL_POLICY_V1.edge, THUMBNAIL_POLICY_V1.smallEdge]);
  });

  it("leaves an oversized export alone", async () => {
    const paint = vi.fn<PicturePainterV1>();
    expect(await thumbnailV1(new Uint8Array(THUMBNAIL_POLICY_V1.maximumSourceBytes + 1), paint, signal)).toBeNull();
    expect(paint).not.toHaveBeenCalled();
  });
});

it("releases the image while a cancelled thumbnail is still decoding", async () => {
  const controller = new AbortController();
  const url = "blob:thumbnail";
  const revoke = vi.fn(), remove = vi.fn();
  let finish: (() => void) | undefined;
  const decoded = new Promise<void>(resolve => { finish = resolve; });
  const mockUrl = class extends URL {
    static createObjectURL() { return url; }
    static revokeObjectURL = revoke;
  };
  vi.stubGlobal("URL", mockUrl);
  vi.stubGlobal("Image", class {
    decode() { return decoded; }
    removeAttribute = remove;
  });
  const reason = new DOMException("Switched documents", "AbortError");
  let error: unknown;
  try {
    const outcome = paintPictureV1({type: "image/svg+xml", bytes: picture}, {width: 160, height: 80}, controller.signal)
      .catch(cause => { error = cause; });
    controller.abort(reason);
    await vi.waitFor(() => expect(revoke).toHaveBeenCalledExactlyOnceWith(url), {timeout: 100});
    expect(remove).toHaveBeenCalledExactlyOnceWith("src");
    await outcome;
    expect(error).toBe(reason);
  } finally {
    finish?.();
    vi.unstubAllGlobals();
  }
});

const keeping = (picturing: ThumbnailPortsV1["picture"] = async () => picture) => {
  let due: (() => void) | null = null;
  const ports = {
    picture: vi.fn<ThumbnailPortsV1["picture"]>(picturing),
    paint: vi.fn<PicturePainterV1>(async () => new Uint8Array(8)),
    keep: vi.fn(async (_id: string, _thumbnail: Uint8Array) => {}),
    schedule: (run: () => void) => { due = run; return () => { if (due === run) due = null; }; },
    report: vi.fn(),
  };
  const idle = async (): Promise<boolean> => {
    const run = due as (() => void) | null;
    due = null;
    run?.();
    await new Promise((resolve) => setTimeout(resolve, 0));
    return run !== null;
  };
  return { ports, keeper: createThumbnailKeeperV1(ports), idle };
};

describe("createThumbnailKeeperV1", () => {
  it("waits for idle, takes the newest save once and skips an unchanged revision", async () => {
    const { ports, keeper, idle } = keeping();
    keeper.saved("a", 1);
    keeper.saved("a", 2);
    expect(ports.picture).not.toHaveBeenCalled();
    await idle();
    keeper.saved("a", 2);
    expect(await idle()).toBe(false);
    expect(ports.keep.mock.calls.map(([id]) => id)).toEqual(["a"]);
  });

  it("runs one at a time and drops the picture of a document that was left", async () => {
    let finish = (_: Uint8Array) => {};
    const { ports, keeper, idle } = keeping((id) => (id === "a" ? new Promise<Uint8Array>((resolve) => { finish = resolve; }) : Promise.resolve(picture)));
    keeper.saved("a", 1);
    await idle();
    keeper.saved("b", 1);
    expect(await idle()).toBe(false);
    finish(picture);
    await new Promise((resolve) => setTimeout(resolve, 0));
    await idle();
    expect(ports.keep.mock.calls.map(([id]) => id)).toEqual(["b"]);
  });

  it("comes back while the save is unconfirmed", async () => {
    const answers = ["later" as const, picture];
    const { ports, keeper, idle } = keeping(async () => answers.shift()!);
    keeper.saved("a", 1);
    await idle();
    expect(ports.keep).not.toHaveBeenCalled();
    await idle();
    expect(ports.keep).toHaveBeenCalledTimes(1);
  });

  it("retries a failing export a bounded number of times, then reports it", async () => {
    const { ports, keeper, idle } = keeping(async () => { throw new Error("still preparing"); });
    keeper.saved("a", 1);
    while (await idle());
    expect(ports.picture).toHaveBeenCalledTimes(THUMBNAIL_POLICY_V1.attempts);
    expect(ports.report).toHaveBeenCalledTimes(1);
  });

  it("does nothing after cancel", async () => {
    const { ports, keeper, idle } = keeping();
    keeper.saved("a", 1);
    keeper.cancel();
    expect(await idle()).toBe(false);
    expect(ports.picture).not.toHaveBeenCalled();
  });
});

it("bounds unfinished thumbnail reads when a row repeatedly reenters view", async () => {
  const pending = Array.from({length: previewScroll.reentries + 1}, () => Promise.withResolvers<{bytes: Uint8Array; revision: number}>());
  let reads = 0;
  const thumbnail = vi.fn(() => pending[reads++]!.promise);
  const library = {thumbnail, subscribe: () => () => {}} as never;
  let deliver: IntersectionObserverCallback = () => {};
  vi.stubGlobal("IntersectionObserver", function (notify: IntersectionObserverCallback) {
    deliver = notify;
    return {observe() {}, unobserve() {}, disconnect() {}};
  });
  vi.stubGlobal("Blob", PlatformBlob);
  const createObjectURL = vi.fn((_blob: Blob) => "blob:scroll/visible");
  vi.stubGlobal("URL", class extends URL { static createObjectURL = createObjectURL; static revokeObjectURL = vi.fn(); });
  const view = render(<DocumentThumbnailRowV1 library={library} id={previewScroll.id} observe={thumbnailVisibilityV1()} />);
  const old = {bytes: bytes(previewScroll.obsoleteResult), revision: 1};
  try {
    const target = view.container.querySelector('[data-semio-document-thumbnail]')!;
    const visible = (isIntersecting: boolean) => act(() => deliver([{target, isIntersecting} as IntersectionObserverEntry], {} as IntersectionObserver));
    for (let turn = 0; turn < previewScroll.reentries; turn++) {
      visible(true);
      if (turn < previewScroll.reentries - 1) visible(false);
    }
    expect(thumbnail).toHaveBeenCalledTimes(previewScroll.maximumUnsettledReads);
    await act(async () => { pending[0]!.resolve(old); });
    expect(thumbnail).toHaveBeenCalledTimes(previewScroll.maximumUnsettledReads + 1);
    expect(createObjectURL).not.toHaveBeenCalled();
    await act(async () => {
      pending[previewScroll.maximumUnsettledReads]!.resolve({bytes: bytes(previewScroll.visibleResult), revision: 2});
    });
    await act(async () => { pending[1]!.resolve(old); });
    expect(createObjectURL).toHaveBeenCalledTimes(1);
    expect(await createObjectURL.mock.calls[0]![0].text()).toBe(previewScroll.visibleResult);
  } finally { view.unmount(); vi.unstubAllGlobals(); }
});
