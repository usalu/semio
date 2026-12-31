export const OBJ_SOURCE_EXTENSION = "SEMIO_obj_source";
export const MAXIMUM_OBJ_SET_BYTES = 8 * 1024 * 1024;

/** 🧭️ Checks a literal relative path in the portable OBJ companion namespace. */
export function isObjCompanionPathV1(value: unknown): value is string {
  return !(typeof value !== "string" || !value || value.length > 256 || value !== value.normalize("NFC") || /[\\:*?"<>|\x00-\x1f\x7f]/u.test(value) || value.startsWith("/") || value.split("/").some((part) => !part || part === "." || part === ".." || /[. ]$/u.test(part) || /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(part)));
}

type EmbeddedView = Readonly<{ buffer: number; offset: number; size: number; stride: number; fallback: boolean; compressed: boolean }>;

function record(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : null;
}

/** 📎️ Verifies the source roster and disjoint, byte-exact ranges before a GLB reference is admitted. */
export function validObjSourceViewsV1(value: unknown, views: readonly EmbeddedView[], binary: number): boolean {
  const carrier = record(value);
  if (!carrier || Object.keys(carrier).length !== 2 || carrier.version !== 1 || !Array.isArray(carrier.files) || carrier.files.length < 2 || carrier.files.length > 64) return false;
  const paths = new Set<string>();
  const ranges: { offset: number; end: number }[] = [];
  let models = 0, libraries = 0, total = 0;
  const encoder = new TextEncoder();
  for (const raw of carrier.files) {
    const file = record(raw);
    if (!file) return false;
    const { path, role, sha256, byteLength, bufferView, mediaType } = file;
    if (!isObjCompanionPathV1(path) || paths.has(path) || typeof sha256 !== "string" || !/^[0-9a-f]{64}$/u.test(sha256)) return false;
    if (typeof bufferView !== "number" || !Number.isInteger(bufferView) || bufferView < 0 ||
        typeof byteLength !== "number" || !Number.isInteger(byteLength) || byteLength < 1) return false;
    if (role === "texture") {
      const png = mediaType === "image/png" && /\.png$/iu.test(path);
      const jpeg = mediaType === "image/jpeg" && /\.jpe?g$/iu.test(path);
      if (Object.keys(file).length !== 6 || (!png && !jpeg)) return false;
    } else {
      if (Object.keys(file).length !== 5) return false;
      if (role === "obj" && /\.obj$/iu.test(path)) models++;
      else if (role === "mtl" && /\.mtl$/iu.test(path)) libraries++;
      else return false;
    }
    const view = views[bufferView];
    if (!view || view.buffer !== 0 || view.fallback || view.compressed || view.stride !== 0 || view.size !== byteLength || view.offset > binary - view.size) return false;
    total += view.size + encoder.encode(path).byteLength;
    if (total > MAXIMUM_OBJ_SET_BYTES) return false;
    paths.add(path);
    ranges.push({ offset: view.offset, end: view.offset + view.size });
  }
  if (models !== 1 || libraries !== 1) return false;
  ranges.sort((left, right) => left.offset - right.offset);
  return ranges.every((range, index) => index === 0 || ranges[index - 1]!.end <= range.offset);
}
