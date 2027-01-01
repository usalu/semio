/** 🖼️ The encoder of one raster export run as a resumable job: PNG stays with the caller's writer, JPEG, WebP and GIF run here. Twin of the Rust module. */
import { JpegRowEncoder } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/✍️encode/🟦️.ts";
import { WebpEncodeJob } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🌐️webp/✍️encode/🟦️.ts";
import { GifQuantizeJob } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🎨️quantize/🟦️.ts";
import { PAGE_BYTES } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📄️pages/🟦️.ts";
import { GifEncodeJob } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🧵️encode-job/🟦️.ts";

export const RASTER_PIXELS_PER_TURN = 16_384;
const MATTE = [255, 255, 255] as const;

export type RasterCodecFormat = "jpg" | "webp" | "gif";
export type RasterCodecOptions = { readonly quality: number; readonly dither: boolean };
export type RasterCodecImage = { readonly width: number; readonly height: number; readonly pixels: Uint8Array };

export class RasterCodec {
  private jpeg: JpegRowEncoder | null = null;
  private webp: WebpEncodeJob | null = null;
  private quantize: GifQuantizeJob | null = null;
  private gif: GifEncodeJob | null = null;
  private readonly page: number[] = [];
  private readonly pages: Uint8Array[] = [];
  private bytes = 0;
  private file: Uint8Array | null = null;
  private pixels: Uint8Array;
  private readonly width: number;
  private readonly height: number;

  constructor(format: RasterCodecFormat, image: RasterCodecImage, options: RasterCodecOptions) {
    const { width, height, pixels } = image;
    this.pixels = pixels;
    this.width = width;
    this.height = height;
    if (format === "jpg") this.jpeg = new JpegRowEncoder(width, height, options.quality, MATTE);
    else if (format === "webp") this.webp = new WebpEncodeJob(width, height);
    else this.quantize = new GifQuantizeJob(width, height, { dither: options.dither, matte: MATTE });
  }

  /** ✂️ Hands a paging encoder its next rows, at most one mebibyte and whole units of eight; `false` once it has the whole image. */
  private feed(job: WebpEncodeJob | GifQuantizeJob): boolean {
    const row = job.receivedRows();
    if (row === this.height) return false;
    const stride = this.width * 4;
    const rows = Math.max(8, Math.floor(PAGE_BYTES / stride / 8) * 8);
    job.pushRows(this.pixels.subarray(row * stride, Math.min(this.height, row + rows) * stride), row);
    return true;
  }

  /** 📤️ Takes the pages an encoder has ready, refusing a file past `maximum` as soon as it is known. */
  private drain(job: WebpEncodeJob | GifEncodeJob, maximum: number): void {
    for (let page = job.takePage(); page; page = job.takePage()) {
      this.bytes += page.length;
      if (this.bytes > maximum) throw RangeError("drawing.export.download-size");
      this.pages.push(page);
    }
  }

  private join(): void {
    this.file = new Uint8Array(this.bytes);
    let at = 0;
    for (const page of this.pages.splice(0)) {
      this.file.set(page, at);
      at += page.length;
    }
  }

  /** ▶️ One bounded step; `true` once the whole file of at most `maximum` bytes is ready. */
  advance(maximum: number): boolean {
    if (this.file) return true;
    if (this.jpeg) {
      this.jpeg.encode(this.pixels, 0, this.page);
      if (this.page.length > maximum) throw RangeError("drawing.export.download-size");
      if (this.jpeg.done()) this.file = Uint8Array.from(this.page);
    } else if (this.webp) {
      if (!this.feed(this.webp)) {
        const { done } = this.webp.advance(RASTER_PIXELS_PER_TURN);
        if (this.webp.bufferedLength() > maximum) throw RangeError("drawing.export.download-size");
        if (done) {
          this.drain(this.webp, maximum);
          this.join();
        }
      }
    } else if (this.quantize) {
      if (!this.feed(this.quantize) && this.quantize.advance(RASTER_PIXELS_PER_TURN).done) {
        this.gif = new GifEncodeJob(this.quantize.result()!);
        this.quantize = null;
      }
    } else if (this.gif) {
      const { done } = this.gif.advance(RASTER_PIXELS_PER_TURN);
      this.drain(this.gif, maximum);
      if (done) this.join();
    }
    return this.file !== null;
  }

  result(): Uint8Array {
    if (!this.file) throw Error("Raster export incomplete");
    return this.file;
  }

  /** 🛑️ Frees the working memory; the job never finishes afterwards. */
  cancel(): void {
    this.webp?.cancel();
    this.quantize?.cancel();
    this.gif?.cancel();
    this.jpeg = this.webp = this.quantize = this.gif = null;
    this.file = null;
    this.page.length = this.pages.length = 0;
    this.pixels = new Uint8Array(0);
  }
}
