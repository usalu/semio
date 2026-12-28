/** 🖼️ An imported picture as a drawing names it: the original file by content and the upright extent. The producer side:
 * header probe, limits checked before any edit, and the blobs to store. The twin of `🦀️.rs`.
 * @see ./🔣️.json */
import { BYTE_CHUNK_BYTES, ByteTreeJob } from "../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";
import { BLOB_LIMIT_TEXTS, blobLimitRefusal, type BlobCharge, type BlobLimitCode, type BlobLimits } from "../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧯️blob-limits/🟦️.ts";
import { PICTURE_ROW_PIXELS, PICTURE_WHOLE_PIXELS, pictureLayout, type PictureWholeReason } from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🌊️rows/🖼️picture/🟦️.ts";
import { encodedOrientation, orientedSize, type Orientation } from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";

export type PictureMediaType = "image/png" | "image/jpeg";
/** 🧾️ The persisted record of an imported picture. */
export type PictureOriginal = Readonly<{ width: number; height: number; root: string; byteSize: number; mediaType: PictureMediaType }>;
/** 🔎️ What the header of a picture file states; `width` and `height` are upright. */
export type PictureHeader = Readonly<{ mediaType: PictureMediaType; storedWidth: number; storedHeight: number; width: number; height: number; orientation: Orientation }>;
/** 📤️ One blob to store: its address and the run of the file it holds. */
export type PictureChunk = Readonly<{ hash: string; start: number; end: number }>;
/** ✅️ An admitted picture: the record, then every blob to store, chunks before the root. */
export type AdmittedPicture = Readonly<{ asset: PictureOriginal; chunks: readonly PictureChunk[]; rootBytes: Uint8Array }>;

export const PICTURE_TEXTS = {
  ...BLOB_LIMIT_TEXTS,
  "drawing.asset.unreadable-picture": { en: "This file is not a PNG or JPEG picture that can be read.", de: "Diese Datei ist kein lesbares PNG- oder JPEG-Bild." },
  "drawing.asset.progressive-too-large": { en: "This progressive JPEG has more than 16.7 megapixels. A progressive picture has to be decoded as a whole; save it as a baseline JPEG or make it smaller.", de: "Dieses progressive JPEG hat mehr als 16,7 Megapixel. Ein progressives Bild muss als Ganzes dekodiert werden; speichern Sie es als Baseline-JPEG oder verkleinern Sie es." },
  "drawing.asset.multi-scan-too-large": { en: "This JPEG has more than 16.7 megapixels and stores its colours in separate passes, so it has to be decoded as a whole. Save it again as an ordinary JPEG or make it smaller.", de: "Dieses JPEG hat mehr als 16,7 Megapixel und speichert seine Farben in getrennten Durchläufen, muss also als Ganzes dekodiert werden. Speichern Sie es neu als gewöhnliches JPEG oder verkleinern Sie es." },
  "drawing.asset.interlaced-too-large": { en: "This interlaced PNG has more than 16.7 megapixels. An interlaced picture has to be decoded as a whole; save it without interlacing or make it smaller.", de: "Dieses verschachtelte (Interlaced) PNG hat mehr als 16,7 Megapixel. Ein verschachteltes Bild muss als Ganzes dekodiert werden; speichern Sie es ohne Interlacing oder verkleinern Sie es." },
  "drawing.asset.too-large-to-decode": { en: "This picture has more than 67 megapixels, which is more than can be shown. Make it smaller.", de: "Dieses Bild hat mehr als 67 Megapixel und ist damit zu groß zum Anzeigen. Verkleinern Sie es." },
  "drawing.asset.side-too-long": { en: "This picture is wider or taller than 16384 pixels. Make it smaller.", de: "Dieses Bild ist breiter oder höher als 16384 Pixel. Verkleinern Sie es." },
  "drawing.asset.old-form": {
    en: "This drawing stores pictures in an old form and cannot be opened. Import the pictures into a new drawing again.",
    de: "Diese Zeichnung speichert Bilder in einer alten Form und kann nicht geöffnet werden. Importieren Sie die Bilder erneut in eine neue Zeichnung.",
  },
} as const;
export type PictureRefusalCode = BlobLimitCode | "drawing.asset.unreadable-picture" | "drawing.asset.too-large-to-decode" | "drawing.asset.side-too-long" | `drawing.asset.${"progressive" | "multi-scan" | "interlaced"}-too-large`;

const WHOLE_REFUSALS = { "progressive-jpeg": "drawing.asset.progressive-too-large", "multi-scan-jpeg": "drawing.asset.multi-scan-too-large", "interlaced-png": "drawing.asset.interlaced-too-large" } as const satisfies Record<PictureWholeReason, PictureRefusalCode>;

/** 🚫️ Why a picture is not admitted. */
export class PictureRefusal extends Error {
  constructor(readonly code: PictureRefusalCode) {
    super(code);
  }
  get notice(): Readonly<{ en: string; de: string }> {
    return PICTURE_TEXTS[this.code];
  }
}

/** 🔎️ Reads type and extent from the header alone, without decoding; `null` for anything else. */
export function probePicture(bytes: Uint8Array): PictureHeader | null {
  const stored = pictureLayout(bytes);
  if (!stored) return null;
  const orientation = encodedOrientation(bytes);
  const [width, height] = orientedSize(stored.width, stored.height, orientation);
  return { mediaType: stored.mediaType, storedWidth: stored.width, storedHeight: stored.height, width, height, orientation };
}

/** ⚖️ The bytes a stored picture file takes: the file and its root blob. */
export const pictureCharge = (byteSize: number): number => byteSize + 13 + 32 * Math.ceil(byteSize / BYTE_CHUNK_BYTES);

/** 📦️ Admits one picture file, whose private metadata is already removed, one chunk per step. Nothing is written before
 * `finish` accepts it, so a refusal or a dropped job leaves neither blobs nor an edit. */
export class PictureAdmissionJob {
  private readonly tree: ByteTreeJob;
  private readonly chunks: PictureChunk[] = [];
  private readonly header: PictureHeader;
  private at = 0;

  constructor(private readonly bytes: Uint8Array, private readonly limits: BlobLimits) {
    if (bytes.length > limits.blobBytes) throw new PictureRefusal("sync.blob-too-large");
    const header = probePicture(bytes);
    if (!header) throw new PictureRefusal("drawing.asset.unreadable-picture");
    const pixels = header.width * header.height, { whole } = pictureLayout(bytes)!;
    if (pixels > limits.picturePixels) throw new PictureRefusal("sync.picture-too-large");
    if (whole && pixels > PICTURE_WHOLE_PIXELS) throw new PictureRefusal(WHOLE_REFUSALS[whole]);
    if (pixels > PICTURE_ROW_PIXELS) throw new PictureRefusal("drawing.asset.too-large-to-decode");
    if (Math.max(header.width, header.height) > 16_384) throw new PictureRefusal("drawing.asset.side-too-long");
    this.header = header;
    this.tree = new ByteTreeJob(bytes.length);
  }

  /** 📊️ Bytes addressed so far, of all. */
  get progress(): Readonly<{ completed: number; total: number }> {
    return { completed: this.at, total: this.bytes.length };
  }

  /** ➕️ Addresses the next chunk; answers whether more remain. */
  advance(): boolean {
    const length = this.tree.nextLength;
    if (length === undefined) return false;
    const end = this.at + length;
    this.chunks.push({ hash: this.tree.push(this.bytes.subarray(this.at, end)), start: this.at, end });
    this.at = end;
    return this.tree.nextLength !== undefined;
  }

  /** 🏁️ Checks the document and upload limits against what is already held, then answers what to store and name. */
  finish(held: readonly BlobCharge[], unconfirmedBytes: number): AdmittedPicture {
    while (this.advance());
    const { reference, root } = this.tree.finish();
    const refusal = blobLimitRefusal(this.limits, held, unconfirmedBytes, [{ ...reference, bytes: pictureCharge(reference.byteSize) }]);
    if (refusal) throw new PictureRefusal(refusal);
    const { width, height, mediaType } = this.header;
    return { asset: { width, height, root: reference.root, byteSize: reference.byteSize, mediaType }, chunks: this.chunks, rootBytes: root };
  }
}
