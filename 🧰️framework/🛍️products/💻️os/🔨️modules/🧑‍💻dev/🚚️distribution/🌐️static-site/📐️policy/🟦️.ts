/** 📦️ Maximum encoded bytes per static site part. */
export const STATIC_SITE_PART_BYTES = 20 * 1024 * 1024;

/** 📏️ Accepts positive integer sizes within the static site part limit. */
export function staticSitePartSizeV1(bytes: unknown): bytes is number {
  return typeof bytes === "number" && Number.isSafeInteger(bytes) && bytes >= 1 && bytes <= STATIC_SITE_PART_BYTES;
}
