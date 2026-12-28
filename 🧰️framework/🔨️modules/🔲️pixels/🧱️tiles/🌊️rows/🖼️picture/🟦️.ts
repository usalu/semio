/** 🖼️ Decodes a PNG or JPEG file into the tile tree of its upright picture: row by row where the format allows it, so a
 * large photo never exists decoded as a whole, and as one raster otherwise. The twin of `🦀️.rs`.
 * @see ../🟦️.ts */
import { JpegDecodeJob } from "../../../📸️jpeg/📥️decode/🟦️.ts";
import { PngDecodeJob } from "../../../📷️png/📥️decode/🟦️.ts";
import { encodedOrientation } from "../../../🖼️image/🧭️orientation/🟦️.ts";
import { RowEncodeJob, type RowPreview, type TileBlobs, type TiledImageRefV1 } from "../../🟦️.ts";

/** ⚖️ The most pixels of a picture decoded by rows. */
export const PICTURE_ROW_PIXELS = 67_108_864;
/** ⚖️ The most pixels of a picture that has to be decoded as a whole. */
export const PICTURE_WHOLE_PIXELS = 16_777_216;

/** 🐘️ Why a picture cannot be decoded by rows. */
export type PictureWholeReason = "progressive-jpeg" | "multi-scan-jpeg" | "interlaced-png";
/** 🔎️ What the header of a picture file states, as stored. */
export type PictureLayout = Readonly<{ mediaType: "image/png" | "image/jpeg"; width: number; height: number; whole: PictureWholeReason | null }>;

const PNG = [0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52];
const word16 = (bytes: Uint8Array, at: number) => bytes[at]! * 256 + bytes[at + 1]!;
const word32 = (bytes: Uint8Array, at: number) => word16(bytes, at) * 65_536 + word16(bytes, at + 2);

/** 🔎️ Reads type, stored extent and decoding form up to the first scan, without decoding; `null` for anything else. */
export function pictureLayout(bytes: Uint8Array): PictureLayout | null {
  if (bytes.length >= 29 && PNG.every((byte, at) => bytes[at] === byte)) {
    const width = word32(bytes, 16), height = word32(bytes, 20);
    return width && height ? { mediaType: "image/png", width, height, whole: bytes[28] ? "interlaced-png" : null } : null;
  }
  if (bytes[0] !== 0xff || bytes[1] !== 0xd8) return null;
  let frame: { width: number; height: number; components: number; progressive: boolean } | undefined;
  for (let at = 2; at + 4 <= bytes.length && bytes[at] === 0xff; ) {
    const marker = bytes[at + 1]!;
    if (marker === 0xff) at += 1;
    else if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd8)) at += 2;
    else if (marker === 0xd9) return null;
    else if (marker === 0xda) {
      if (!frame || !frame.width || !frame.height || at + 5 > bytes.length) return null;
      const whole = frame.progressive ? "progressive-jpeg" : bytes[at + 4] !== frame.components ? "multi-scan-jpeg" : null;
      return { mediaType: "image/jpeg", width: frame.width, height: frame.height, whole };
    } else {
      if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc) {
        if (at + 10 > bytes.length) return null;
        frame = { width: word16(bytes, at + 7), height: word16(bytes, at + 5), components: bytes[at + 9]!, progressive: (marker & 3) === 2 };
      }
      at += 2 + word16(bytes, at + 2);
    }
  }
  return null;
}

/** 📊️ Decoded pixels and filed tiles so far. */
export type PictureTilesProgress = Readonly<{ pixels: number; totalPixels: number; tiles: number; totalTiles: number; done: boolean }>;

type Band = Readonly<{ width: number; height: number; pixels: Uint8Array }>;
const grant = { maximumItems: 4096, maximumCopyBytes: 1_048_576, maximumCapacityBytes: 1_073_741_824, maximumReleaseBytes: 1_073_741_824, maximumDepth: 8 };

/** 🌊️ A resumable decoding into tiles; cancel it by dropping it. `result` appears only after the whole file was read. */
export class PictureTilesJob {
  readonly layout: PictureLayout;
  private readonly png: PngDecodeJob | undefined;
  private readonly jpeg: JpegDecodeJob | undefined;
  private readonly tiles: RowEncodeJob;
  private band: Band | undefined;
  private taken = 0;
  private rows = 0;
  private decoded = false;

  constructor(bytes: Uint8Array, previewSide: number) {
    const layout = pictureLayout(bytes);
    if (!layout) throw new RangeError("Unreadable picture");
    const maxPixels = layout.whole ? PICTURE_WHOLE_PIXELS : PICTURE_ROW_PIXELS;
    if (layout.width * layout.height > maxPixels) throw new RangeError("Picture pixel limit exceeded");
    this.layout = layout;
    this.tiles = new RowEncodeJob(layout.width, layout.height, encodedOrientation(bytes), previewSide);
    if (layout.mediaType === "image/png") this.png = new PngDecodeJob({ data: bytes, maxPixels, maxBytes: 67_108_864, maxChunks: 65_536 });
    else this.jpeg = new JpegDecodeJob({ data: bytes, maxPixels, maxBytes: 67_108_864, maxSegments: 65_536, maxWorkingBytes: 536_870_912 });
    if (!layout.whole) (this.png ?? this.jpeg!).banded();
  }

  get result(): TiledImageRefV1 | undefined {
    return this.decoded ? this.tiles.result : undefined;
  }

  get progress(): PictureTilesProgress {
    const { completed, total } = this.tiles.progress;
    return { pixels: this.rows * this.layout.width, totalPixels: this.layout.width * this.layout.height, tiles: completed, totalTiles: total, done: this.result !== undefined };
  }

  /** 🔎️ The average of the rows filed so far. */
  preview(): RowPreview {
    return this.tiles.preview();
  }

  /** 👣️ Takes at most `units` steps: one decoder turn, one row or one tile each. */
  step(blobs: TileBlobs, units: number): PictureTilesProgress {
    for (let unit = 0; unit < units && !this.result; unit++) {
      if (this.band && this.tiles.wantsRow) this.feed(this.band);
      else if (!this.band && !this.decoded) this.decode();
      else this.tiles.step(blobs, 1);
    }
    return this.progress;
  }

  private feed(band: Band): void {
    const stride = band.width * 4;
    this.tiles.accept(band.pixels.subarray(this.taken * stride, (this.taken + 1) * stride));
    this.rows++;
    if (++this.taken < band.height) return;
    this.band = undefined;
    this.taken = 0;
    if (!this.layout.whole) (this.png ?? this.jpeg!).resume();
  }

  private decode(): void {
    let done: boolean, moved: number;
    if (this.png) {
      const turn = this.png.advance(grant);
      done = turn.progress.done;
      moved = turn.receipt.copiedItems;
    } else {
      const turn = this.jpeg!.advance(grant);
      done = turn.progress.done;
      moved = turn.receipt.copiedItems;
    }
    if (!this.layout.whole) this.band = (this.png ?? this.jpeg!).band();
    if (this.band) return;
    if (done) {
      this.decoded = true;
      if (this.layout.whole) this.band = (this.png ?? this.jpeg!).result();
    } else if (!moved) throw new RangeError("Picture decoding cannot continue");
  }
}
