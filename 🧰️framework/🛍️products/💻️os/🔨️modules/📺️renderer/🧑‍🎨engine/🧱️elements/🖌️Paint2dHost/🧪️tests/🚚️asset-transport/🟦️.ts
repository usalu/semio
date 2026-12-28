/** 🚚️ Across an edit sequence a raster canvas receives and decodes an image only when it lacks its digest, checked against `sharp` pixels. */
import { createHash } from "node:crypto";
import sharp from "sharp";
import { expect, test } from "vitest";
import lifetime from "./lifetime.json";
import { retainPaint2dAssetCacheV1, Paint2dImageLedger, parsePaint2dAssets, type Paint2dAssetRecord, type Paint2dImageSink } from "../../🖼️images/🟦️.ts";
import fixture from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🚚️asset-transport/🔣️.json";

type ImageName = keyof typeof fixture.images;

const pixelsOf = (name: ImageName) => {
  const { width, height, rgba } = fixture.images[name];
  return Buffer.from(Array.from({ length: width * height }, () => rgba).flat());
};

const record = async (name: ImageName): Promise<Paint2dAssetRecord> => {
  const { width, height } = fixture.images[name];
  const png = await sharp(pixelsOf(name), { raw: { width, height, channels: 4 } }).png().toBuffer();
  return { digest: createHash("sha256").update(pixelsOf(name)).digest("hex"), mime: "image/png", data: png.toString("base64") };
};

function canvas() {
  const queued = new Map<string, { bytes: Uint8Array }>(), held = new Map<string, { bytes: Uint8Array }>();
  const calls = { uploads: [] as string[], shares: [] as string[][], releases: [] as string[] };
  const sink: Paint2dImageSink = {
    uploadRasterImageKey: (key, bytes) => { calls.uploads.push(key); queued.set(key, { bytes }); },
    shareRasterImageKey: (source, key) => {
      const pending = queued.get(source), image = pending ?? held.get(source);
      if (!image) return false;
      calls.shares.push([source, key]);
      (pending ? queued : held).set(key, image);
      return true;
    },
    releaseRasterImageKey: key => { calls.releases.push(key); queued.delete(key); held.delete(key); },
    holdsRasterImageKey: key => held.has(key) && !queued.has(key),
  };
  const settle = () => { for (const [key, image] of queued) held.set(key, image); queued.clear(); };
  const clear = () => { calls.uploads.length = 0; calls.shares.length = 0; calls.releases.length = 0; };
  return { sink, calls, held, settle, clear };
}

const decode = (data: string) => new Uint8Array(Buffer.from(data, "base64"));

test("only unheld digests are uploaded, shared images are not decoded again and unnamed ones are released", async () => {
  const session = canvas(), ledger = new Paint2dImageLedger(decode);
  for (const step of fixture.steps) {
    const assets = Object.fromEntries(await Promise.all(Object.entries(step.assets).map(async ([key, name]) => [key, await record(name as ImageName)] as const)));
    session.clear();
    ledger.sync(session.sink, assets);
    session.settle();
    expect(session.calls, step.name).toEqual({ uploads: step.uploads, shares: step.shares, releases: step.releases });
    expect([...session.held.keys()].sort(), step.name).toEqual(Object.keys(step.assets).sort());
    for (const [key, name] of Object.entries(step.assets)) {
      const decoded = await sharp(Buffer.from(session.held.get(key)!.bytes)).ensureAlpha().raw().toBuffer();
      expect(decoded.equals(pixelsOf(name as ImageName)), `${step.name} ${key}`).toBe(true);
    }
  }
});

test("a new canvas receives every image and a cancelled decode is sent again", async () => {
  const assets = { base: await record("red"), overlay: await record("green") };
  const session = canvas(), ledger = new Paint2dImageLedger(decode);
  ledger.sync(session.sink, assets);
  ledger.forgetUnheld(session.sink);
  session.clear();
  ledger.sync(session.sink, assets);
  expect(session.calls.uploads).toEqual(["base", "overlay"]);
  session.settle();
  session.clear();
  ledger.sync(session.sink, assets);
  expect(session.calls.uploads).toEqual([]);
  ledger.reset();
  ledger.sync(session.sink, assets);
  expect(session.calls.uploads).toEqual(["base", "overlay"]);
});

test("every reader of one assets string shares one parse, and a broken string reads as no images", async () => {
  const json = JSON.stringify({ layer: await record(Object.keys(fixture.images)[0] as ImageName) });
  expect(parsePaint2dAssets(json)).toEqual(JSON.parse(json));
  expect(parsePaint2dAssets(json)).toBe(parsePaint2dAssets(json));
  for (const broken of [undefined, "", "[1]", "{"]) expect(parsePaint2dAssets(broken)).toEqual({});
});

test("the final paint reader releases decoded scene descriptions exactly once", async () => {
  const json = JSON.stringify({ layer: await record("red") });
  const first = parsePaint2dAssets(json);
  const releases = new Map<string, () => void>();
  for (const [action, id, shared] of lifetime) {
    if (action === "open") releases.set(String(id), retainPaint2dAssetCacheV1());
    else releases.get(String(id))!();
    await Promise.resolve();
    const current = parsePaint2dAssets(json);
    expect(current === first).toBe(shared);
    expect(current).toEqual(first);
  }
});
