/** 🧮️ Which images the canvas of one paint session holds, by content digest, so an unchanged image is never sent or decoded again. */

/** 🪪️ One scene image: the digest names its content, `data` is its base64 PNG. */
export type Paint2dAssetRecord = { readonly digest: string; readonly mime?: string; readonly data: string };

const parsed: { readonly json: string; readonly assets: Readonly<Record<string, Paint2dAssetRecord>> }[] = [];

/** 📦️ Parses a scene's assets string once for every reader of it. The last two strings are kept, one per live scene revision;
 * the result is shared and read-only. */
export function parsePaint2dAssets(json: string | undefined): Readonly<Record<string, Paint2dAssetRecord>> {
  const text = json || "{}";
  const known = parsed.find((entry) => entry.json === text);
  if (known) return known.assets;
  let assets: Record<string, Paint2dAssetRecord> = {};
  try {
    const value = JSON.parse(text) as unknown;
    if (value && typeof value === "object" && !Array.isArray(value)) assets = value as Record<string, Paint2dAssetRecord>;
  } catch {}
  parsed.unshift({ json: text, assets });
  parsed.length = Math.min(parsed.length, 2);
  return assets;
}

/** 🖌️ The image calls of a raster session. */
export type Paint2dImageSink = {
  uploadRasterImageKey(key: string, bytes: Uint8Array): void;
  shareRasterImageKey(source: string, key: string): boolean;
  releaseRasterImageKey(key: string): void;
  holdsRasterImageKey(key: string): boolean;
};

/** 📒️ Mirrors the images one session was given. A new session (first attach, reload, second window) starts empty and receives all. */
export class Paint2dImageLedger {
  private readonly digests = new Map<string, string>();

  constructor(private readonly decode: (data: string) => Uint8Array) {}

  reset(): void {
    this.digests.clear();
  }

  /** 🔁️ Sends only images whose digest the session lacks, reuses one already sent under another key and releases unnamed keys. */
  sync(sink: Paint2dImageSink, assets: Readonly<Record<string, Paint2dAssetRecord>>): void {
    for (const [key, asset] of Object.entries(assets)) {
      if (this.digests.get(key) === asset.digest) continue;
      const source = [...this.digests].find(([, digest]) => digest === asset.digest)?.[0];
      if (source === undefined || !sink.shareRasterImageKey(source, key)) {
        try {
          sink.uploadRasterImageKey(key, this.decode(asset.data));
        } catch {
          this.digests.delete(key);
          continue;
        }
      }
      this.digests.set(key, asset.digest);
    }
    for (const key of [...this.digests.keys()]) {
      if (Object.hasOwn(assets, key)) continue;
      sink.releaseRasterImageKey(key);
      this.digests.delete(key);
    }
  }

  /** 🛑️ Forgets the images still queued for decoding, so that the next scene sends them again. */
  forgetUnheld(sink: Paint2dImageSink): void {
    for (const key of [...this.digests.keys()]) if (!sink.holdsRasterImageKey(key)) this.digests.delete(key);
  }
}
