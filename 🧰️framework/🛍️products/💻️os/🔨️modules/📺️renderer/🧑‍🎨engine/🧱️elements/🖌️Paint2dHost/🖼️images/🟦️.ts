/** 🧮️ Which images the canvas of one paint session holds, by content digest, so an unchanged image is never sent or decoded again. */

/** 🪪️ One scene image: `digest` is an opaque key that changes exactly when the visible pixels change, `mime` says how `data` is encoded and `width`/`height` are its pixels. A record whose image is not here yet has no `data`: the guest pages it under `content`, or it is `pending` there itself. */
export type Paint2dAssetRecord = { readonly digest: string; readonly mime?: string; readonly width?: number; readonly height?: number; readonly data?: string; readonly content?: string; readonly pending?: boolean; readonly named?: string };

/** 🫥️ Whether the image of `asset` is still to come. */
export function paint2dAssetAwaited(asset: Paint2dAssetRecord | null | undefined): boolean {
  return !!asset && asset.data === undefined && (asset.pending === true || typeof asset.content === "string");
}

const PARSED_KEPT = 8;
const CACHE_CHARACTER_LIMIT = 4 * 1024 * 1024;
const parsed: { readonly json: string; readonly assets: Readonly<Record<string, Paint2dAssetRecord>> }[] = [];
let cacheUsers = 0;

/** 🪶️ Holds shared parses while a paint surface is alive; the last release retires every cached scene. */
export function retainPaint2dAssetCacheV1(): () => void {
  cacheUsers++;
  let held = true;
  return () => {
    if (!held) return;
    held = false;
    if (--cacheUsers === 0) { parsed.length = 0; resolved.length = 0; }
  };
}

function remember(json: string, assets: Readonly<Record<string, Paint2dAssetRecord>>): void {
  parsed.unshift({ json, assets });
  while (parsed.length > 1 && (parsed.length > PARSED_KEPT || parsed.reduce((sum, entry) => sum + entry.json.length, 0) > CACHE_CHARACTER_LIMIT)) parsed.pop();
}

function readAssets(text: string): Readonly<Record<string, Paint2dAssetRecord>> {
  let assets: Record<string, Paint2dAssetRecord> = {};
  try {
    const value = JSON.parse(text) as unknown;
    if (value && typeof value === "object" && !Array.isArray(value)) assets = value as Record<string, Paint2dAssetRecord>;
  } catch {}
  return assets;
}

/** 📦️ Parses a scene's assets string once for every reader of it. Recent scenes share a bounded cache; the current oversized scene stands alone. */
export function parsePaint2dAssets(json: string | undefined): Readonly<Record<string, Paint2dAssetRecord>> {
  const text = json || "{}";
  const known = parsed.find((entry) => entry.json === text);
  if (known) return known.assets;
  const assets = readAssets(text);
  remember(text, assets);
  return assets;
}

type DocumentLayer = { readonly id?: string; readonly kind?: string; readonly visible?: boolean; readonly imageKey?: string; readonly mask?: { readonly enabled?: boolean; readonly imageKey?: string } | null; readonly children?: readonly DocumentLayer[] };

/** 🧷️ Which image key every layer and mask of a document-sync string paints from: what stays the same while the key of
 * repainted pixels changes. A pixel layer or a mask that has no image yet is listed with an empty key. */
export function paint2dImageSlots(documentJson: string | undefined): Readonly<Record<string, string>> {
  const slots: Record<string, string> = {};
  const visit = (layers: readonly DocumentLayer[] | undefined, depth: number): void => {
    for (const layer of depth > 32 ? [] : layers ?? []) {
      if (layer.imageKey || layer.kind === "pixel") slots[`pixels:${layer.id}`] = layer.imageKey ?? "";
      slots[`mask:${layer.id}`] = layer.mask?.imageKey ?? "";
      visit(layer.children, depth + 1);
    }
  };
  try {
    visit((JSON.parse(documentJson || "{}") as { readonly layers?: readonly DocumentLayer[] } | null)?.layers, 0);
  } catch {}
  return slots;
}

/** 👀️ The image keys the visible layers of a document-sync string paint from. */
function visibleImageKeys(documentJson: string | undefined): ReadonlySet<string> {
  const keys = new Set<string>();
  const visit = (layers: readonly DocumentLayer[] | undefined, depth: number): void => {
    for (const layer of depth > 32 ? [] : layers ?? []) {
      if (layer.visible === false) continue;
      if (layer.imageKey) keys.add(layer.imageKey);
      if (layer.mask?.imageKey && layer.mask.enabled !== false) keys.add(layer.mask.imageKey);
      visit(layer.children, depth + 1);
    }
  };
  try {
    visit((JSON.parse(documentJson || "{}") as { readonly layers?: readonly DocumentLayer[] } | null)?.layers, 0);
  } catch {}
  return keys;
}

/** 🔑️ The images an assets lane names by content reference instead of carrying them, those of visible layers first. */
export function paint2dImageReferences(json: string | undefined, documentJson?: string): readonly { readonly digest: string; readonly content: string; readonly slot?: string }[] {
  if (!json?.includes('"content"')) return [];
  const visible = visibleImageKeys(documentJson);
  const slots = new Map(Object.entries(paint2dImageSlots(documentJson)).map(([slot, key]) => [key, slot]));
  return Object.entries(parsePaint2dAssets(json))
    .sort(([a], [b]) => Number(visible.has(b)) - Number(visible.has(a)))
    .flatMap(([key, asset]) => (typeof asset?.content === "string" && typeof asset.digest === "string" && asset.data === undefined ? [{ digest: asset.digest, content: asset.content, slot: slots.get(key) }] : []));
}

type ResolvedPaintImage = { readonly data: string | undefined; readonly stand: string | undefined };
const resolved: { readonly json: string; readonly images: readonly ResolvedPaintImage[]; readonly text: string }[] = [];

/** 🧩️ The assets string a paint host reads: every referenced image `lookup` holds becomes its record's `data`. One still
 * coming shows the superseded image `interim` names for it, under that image's digest, with its own in `named`; the others
 * stay without. The same lane and images give the same string, and it is never parsed again. */
export function resolvePaint2dAssets(json: string, lookup: (digest: string) => string | undefined, interim: (digest: string) => string | undefined = () => undefined): string {
  if (!json.includes('"content"')) return json;
  const entries = Object.entries(readAssets(json));
  const images = entries.map(([, asset]): ResolvedPaintImage => {
    if (asset?.content === undefined) return { data: asset?.data, stand: undefined };
    const current = lookup(asset.digest);
    if (current !== undefined) return { data: current, stand: undefined };
    const stand = interim(asset.digest);
    const data = stand === undefined ? undefined : lookup(stand);
    return { data, stand: data === undefined ? undefined : stand };
  });
  const known = resolved.find((entry) => entry.json === json && entry.images.length === images.length && entry.images.every((image, index) => {
    const current = images[index]!;
    return image.data === current.data && image.stand === current.stand;
  }));
  if (known) {
    if (!parsed.some((entry) => entry.json === known.text)) parsePaint2dAssets(known.text);
    return known.text;
  }
  const assets: Record<string, Paint2dAssetRecord> = {};
  const members = entries.map(([id, asset], index) => {
    const { data: image, stand } = images[index]!;
    const { content, data, ...rest } = asset ?? ({} as Paint2dAssetRecord);
    const head = stand !== undefined ? { ...rest, digest: stand, named: rest.digest, content } : image === undefined && content !== undefined ? { ...rest, content } : rest;
    assets[id] = image === undefined ? head : { ...head, data: image };
    const text = JSON.stringify(head);
    return `${JSON.stringify(id)}:${image === undefined ? text : `${text.slice(0, -1)},"data":"${image}"}`}`;
  });
  const text = `{${members.join(",")}}`;
  remember(text, assets);
  const size = (entry: typeof resolved[number]) => entry.json.length + entry.text.length + entry.images.reduce<number>((sum, image) => sum + (image.data?.length ?? 0) + (image.stand?.length ?? 0), 0);
  const entry = { json, images, text };
  resolved.unshift(entry);
  while (resolved.length > 1 && (resolved.length > PARSED_KEPT || resolved.reduce((sum, item) => sum + size(item), 0) > CACHE_CHARACTER_LIMIT)) resolved.pop();
  return text;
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
  private readonly sources = new Map<string, Set<string>>();
  private readonly borrowed = new Set<string>();
  private slots: Readonly<Record<string, string>> = {};
  private unpainted: ReadonlySet<string> = new Set();

  private readonly decode: (data: string) => Uint8Array;
  constructor(decode: (data: string) => Uint8Array) {
    this.decode = decode;
  }

  private setDigest(key: string, digest?: string): void {
    const previous = this.digests.get(key);
    if (previous === digest) return;
    if (previous !== undefined) {
      const keys = this.sources.get(previous)!;
      keys.delete(key);
      if (keys.size === 0) this.sources.delete(previous);
    }
    if (digest === undefined) { this.digests.delete(key); return; }
    this.digests.set(key, digest);
    const keys = this.sources.get(digest) ?? new Set<string>();
    keys.add(key);
    this.sources.set(digest, keys);
  }

  reset(): void {
    this.digests.clear();
    this.sources.clear();
    this.borrowed.clear();
    this.slots = {};
    this.unpainted = new Set();
  }

  /** 🖼️ Whether the session was given a picture for `key`. */
  shows(key: string): boolean {
    return this.digests.has(key) || this.borrowed.has(key);
  }

  /** 🫙️ Whether `key` is the first image of a layer or mask that had none: nothing is missing until it arrives. */
  first(key: string): boolean {
    return this.unpainted.has(key);
  }

  /** 🔁️ Sends only images whose digest the session lacks, reuses one already sent under another key and releases unnamed keys.
   * A key whose image is still arriving keeps what the session showed for it. Repainted pixels come under a new key: until
   * its image is here, it shows what the same layer or mask of `slots` showed before, and the old key is released only then. */
  sync(sink: Paint2dImageSink, assets: Readonly<Record<string, Paint2dAssetRecord>>, slots: Readonly<Record<string, string>> = {}): void {
    for (const [slot, key] of Object.entries(slots)) {
      const previous = this.slots[slot];
      if (previous !== undefined && previous !== key && assets[key] && !this.shows(key) && this.shows(previous) && sink.shareRasterImageKey(previous, key)) this.borrowed.add(key);
    }
    for (const [key, asset] of Object.entries(assets)) {
      if (!asset || (asset.data === undefined && typeof asset.digest !== "string") || this.digests.get(key) === asset.digest) continue;
      const source = this.sources.get(asset.digest)?.values().next().value;
      if (source === undefined || !sink.shareRasterImageKey(source, key)) {
        if (asset.data === undefined) continue;
        try {
          sink.uploadRasterImageKey(key, this.decode(asset.data));
        } catch {
          this.setDigest(key);
          continue;
        }
      }
      this.setDigest(key, asset.digest);
      this.borrowed.delete(key);
    }
    for (const key of new Set([...this.digests.keys(), ...this.borrowed])) {
      if (Object.hasOwn(assets, key)) continue;
      sink.releaseRasterImageKey(key);
      this.setDigest(key);
      this.borrowed.delete(key);
    }
    this.unpainted = new Set(Object.entries(slots).flatMap(([slot, key]) => (key !== "" && this.slots[slot] === "" && !this.shows(key) ? [key] : [])));
    this.slots = Object.fromEntries(Object.entries(slots).map(([slot, key]) => [slot, key === "" || this.shows(key) ? key : (this.slots[slot] ?? key)]));
  }

  /** 🛑️ Forgets the images still queued for decoding, so that the next scene sends them again. */
  forgetUnheld(sink: Paint2dImageSink): void {
    for (const key of [...this.digests.keys()]) if (!sink.holdsRasterImageKey(key)) this.setDigest(key);
    for (const key of [...this.borrowed]) if (!sink.holdsRasterImageKey(key)) this.borrowed.delete(key);
  }
}
