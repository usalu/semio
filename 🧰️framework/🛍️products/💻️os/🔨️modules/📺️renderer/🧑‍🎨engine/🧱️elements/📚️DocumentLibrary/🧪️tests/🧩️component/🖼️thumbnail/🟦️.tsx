/** 🧪️ A saved document gets a small picture: bounded, one at a time, once per revision, cancellable. */
import { describe, expect, it, vi } from "vitest";
import { createThumbnailKeeperV1, pictureOutputV1, THUMBNAIL_POLICY_V1, thumbnailV1, type PicturePainterV1, type ThumbnailPortsV1 } from "../../../🖼️thumbnail/🟦️.ts";
import fixtures from "../../🧫️fixtures/🖼️thumbnail/🔣️.json" with { type: "json" };

const signal = new AbortController().signal;
const bytes = (text: string) => new TextEncoder().encode(text);
const picture = bytes(fixtures.pictures[0]!.svg!);

describe("pictureOutputV1", () => {
  it.each(fixtures.ports)("$name", ({ ports, output }) => {
    expect(pictureOutputV1({ io: { ports } } as never)).toEqual(output);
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
