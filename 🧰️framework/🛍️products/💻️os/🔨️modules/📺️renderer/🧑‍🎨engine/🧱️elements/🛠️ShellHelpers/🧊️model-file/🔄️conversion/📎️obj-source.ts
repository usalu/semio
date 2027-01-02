/** 📎️ Embedded original OBJ companion files in a GLB. */
export const OBJ_SOURCE_EXTENSION = "SEMIO_obj_source";

type View = Readonly<{ size: number; stride: number; buffer: number; offset: number; fallback: boolean; compressed: boolean }>;
const MAX_FILES = 64;
export const MAXIMUM_OBJ_SET_BYTES = 8 * 1024 * 1024;
const PATH = /^(?!\/)(?!.*(?:^|\/)\.{1,2}(?:\/|$))(?!.*\/\/)[^\\:\x00-\x1f\x7f?#]+(?<!\/)$/;
const SHA256 = /^[0-9a-f]{64}$/;
const object = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const natural = (value: unknown): value is number => typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/** 🧭️ Checks a literal relative path in the portable OBJ companion namespace. */
export function isObjCompanionPathV1(value: unknown): value is string {
  if (typeof value !== "string" || value.length > 256 || [...value].length > 200 ||
      !PATH.test(value) || value !== value.normalize("NFC") || /[*?"<>|]/u.test(value)) return false;
  return value.split("/").every(part => !/[. ]$/u.test(part) && !/^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(part));
}

/** 🔎️ Validates original-file metadata and each referenced embedded, uncompressed GLB span. */
export function validObjSourceViewsV1(value: unknown, views: readonly View[], binaryBytes: number): boolean {
  if (!object(value) || Object.keys(value).some(key => key !== "version" && key !== "files") ||
      value.version !== 1 || !Array.isArray(value.files) || value.files.length < 2 || value.files.length > MAX_FILES ||
      !natural(binaryBytes)) return false;
  const paths = new Set<string>();
  const ranges: { offset: number; end: number }[] = [];
  const encoder = new TextEncoder();
  let obj = 0, mtl = 0, total = 0;
  for (const file of value.files) {
    if (!object(file) || Object.keys(file).some(key => !["path", "role", "sha256", "byteLength", "bufferView", "mediaType"].includes(key)) ||
        !isObjCompanionPathV1(file.path) || paths.has(file.path) ||
        typeof file.sha256 !== "string" || !SHA256.test(file.sha256) ||
        !natural(file.byteLength) || file.byteLength === 0 || file.byteLength > MAXIMUM_OBJ_SET_BYTES || !natural(file.bufferView)) return false;
    paths.add(file.path);
    if (file.role === "obj") { obj++; if ("mediaType" in file) return false; }
    else if (file.role === "mtl") { mtl++; if ("mediaType" in file) return false; }
    else if (file.role === "texture") { if (file.mediaType !== "image/png" && file.mediaType !== "image/jpeg") return false; }
    else return false;
    const view = views[file.bufferView];
    if (!view || view.buffer !== 0 || view.fallback || view.compressed || view.stride !== 0 ||
        !natural(view.offset) || !natural(view.size) || view.size !== file.byteLength ||
        view.offset > binaryBytes - view.size) return false;
    total += view.size + encoder.encode(file.path).byteLength;
    if (total > MAXIMUM_OBJ_SET_BYTES) return false;
    ranges.push({ offset: view.offset, end: view.offset + view.size });
  }
  if (obj !== 1 || mtl !== 1) return false;
  ranges.sort((left, right) => left.offset - right.offset);
  return ranges.every((range, index) => index === 0 || ranges[index - 1]!.end <= range.offset);
}
