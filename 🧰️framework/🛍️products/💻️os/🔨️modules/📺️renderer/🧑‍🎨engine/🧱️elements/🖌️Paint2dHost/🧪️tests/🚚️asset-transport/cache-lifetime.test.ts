/** 🪶️ Shared asset parses live only while a canvas needs them, with a bound on retained scene data. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { retainPaint2dAssetCacheV1, parsePaint2dAssets, resolvePaint2dAssets } from "../../🖼️images/🟦️.ts";
import fixture from "./cache-lifetime.json" with { type: "json" };

test("the last surface releases shared parses without evicting an open surface", () => {
  const first = retainPaint2dAssetCacheV1(), second = retainPaint2dAssetCacheV1();
  const json = JSON.stringify({ [fixture.key]: { digest: "a", data: fixture.smallData } });
  const parsed = parsePaint2dAssets(json);
  expect(parsePaint2dAssets(json)).toBe(parsed);
  first(); first();
  expect(parsePaint2dAssets(json)).toBe(parsed);
  second();
  expect(parsePaint2dAssets(json)).not.toBe(parsed);
});

test("one large current revision is reused, then retired on replacement and close", () => {
  const release = retainPaint2dAssetCacheV1();
  const json = JSON.stringify({ [fixture.key]: { digest: "large", data: "A".repeat(fixture.largeCharacters) } });
  const first = parsePaint2dAssets(json);
  expect(first[fixture.key]!.data).toHaveLength(fixture.largeCharacters);
  expect(parsePaint2dAssets(json) === first).toBe(true);
  parsePaint2dAssets('{"next":{"digest":"next"}}');
  const replacement = parsePaint2dAssets(json);
  expect(replacement === first).toBe(false);
  release();
  expect(parsePaint2dAssets(json) === replacement).toBe(false);
});

test("a large resolved revision is reused, then retired on replacement and close", () => {
  const release = retainPaint2dAssetCacheV1();
  const json = '{"image":{"digest":"large","content":"blob"}}';
  const data = "A".repeat(fixture.largeCharacters);
  const text = resolvePaint2dAssets(json, () => data);
  const first = parsePaint2dAssets(text);
  expect(parsePaint2dAssets(resolvePaint2dAssets(json, () => data)) === first).toBe(true);
  resolvePaint2dAssets('{"next":{"digest":"other","content":"blob"}}', () => "B");
  const replacement = parsePaint2dAssets(resolvePaint2dAssets(json, () => data));
  expect(replacement === first).toBe(false);
  release();
  expect(parsePaint2dAssets(resolvePaint2dAssets(json, () => data)) === replacement).toBe(false);
});

test("identical preview pixels still adopt the actual image after an interim handoff", async () => {
  const { width, height, visible, requested, reference, steps } = fixture.handoff;
  const png = await sharp(Buffer.from(visible), { raw: { width, height, channels: 4 } }).png().toBuffer();
  expect([...await sharp(png).ensureAlpha().raw().toBuffer()]).toEqual(visible);
  const bytes = png.toString("base64");
  const lane = JSON.stringify({ [fixture.key]: { digest: requested, content: reference, mime: "image/png", width, height } });
  const release = retainPaint2dAssetCacheV1();
  try {
    for (const step of steps) {
      const known = (digest: string) => step.available.includes(digest) ? bytes : undefined;
      const resolved = resolvePaint2dAssets(lane, known, () => step.fallback);
      const asset = parsePaint2dAssets(resolved)[fixture.key]!;
      expect({ digest: asset.digest, named: asset.named ?? null, hasContent: asset.content !== undefined, hasPixels: asset.data !== undefined }).toEqual({ digest: step.digest, named: step.named, hasContent: step.hasContent, hasPixels: step.hasPixels });
      expect(asset.data).toBe(step.hasPixels ? bytes : undefined);
      expect(resolvePaint2dAssets(lane, known, () => step.fallback)).toBe(resolved);
    }
  } finally { release(); }
});
