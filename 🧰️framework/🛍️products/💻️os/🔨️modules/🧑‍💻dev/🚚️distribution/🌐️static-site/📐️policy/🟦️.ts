import schema from "../🧬️schema/🔣️.json" with { type: "json" };

const part = schema.definitions.SplitFile.properties.parts.items.properties.bytes;
export const STATIC_SITE_PART_BYTES = part.maximum;

/** 📏️ Accepts one bounded packed part size under the shared manifest policy. */
export function staticSitePartSizeV1(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= part.minimum && value <= part.maximum;
}
