/** 🖼️ Draw raster references for immutable row-major RGBA8 content. */
import { PAGED_BLOB_MAXIMUM, validPagedBlobReference, type PagedBlobReference } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🟦️.ts";

export type DrawingRasterBlobReference = Readonly<{
  width: number;
  height: number;
  format: "rgba8";
  blob: PagedBlobReference;
}>;

function record(value: unknown, fields: readonly string[]): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value) ||
      Object.keys(value).length !== fields.length || !fields.every(field => Object.hasOwn(value, field))) {
    throw new Error("Invalid Draw raster blob fields");
  }
  return value as Record<string, unknown>;
}

function dimension(value: unknown): number {
  if (typeof value !== "number" || !Number.isInteger(value) || value < 1 || value > PAGED_BLOB_MAXIMUM / 4) {
    throw new Error("Invalid Draw raster blob dimensions");
  }
  return value;
}

/** 🔎️ Admits a compact raster reference and checks its byte and page extents. */
export function parseDrawingRasterBlobReference(value: unknown): DrawingRasterBlobReference {
  const { width: rawWidth, height: rawHeight, format, blob: rawBlob } = record(value, ["width", "height", "format", "blob"]);
  const { version, root, size, pages } = record(rawBlob, ["version", "root", "size", "pages"]);
  const width = dimension(rawWidth);
  const height = dimension(rawHeight);
  if (format !== "rgba8" || version !== 1 || typeof root !== "string" ||
      typeof size !== "number" || typeof pages !== "number" || width > Math.floor(PAGED_BLOB_MAXIMUM / (4 * height))) {
    throw new Error("Invalid Draw raster blob reference");
  }
  const blob = { version, root, size, pages } as const;
  if (size !== width * height * 4 || !validPagedBlobReference(blob)) {
    throw new Error("Invalid Draw raster blob extent");
  }
  return { width, height, format, blob };
}
