const encoder = new TextEncoder();
const unpairedSurrogate = /[\uD800-\uDFFF]/u;

/** 🔤️ Accepts bounded identity text whose UTF-8 lift preserves the original string. */
export function paneWireText(value: unknown, maximum: number): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= maximum &&
    !unpairedSurrogate.test(value) && encoder.encode(value).byteLength <= maximum;
}
