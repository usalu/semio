/** 🧾️ What one export request runs: the refusals of its options, the serializer runs of its typed scales, their pixel limits and progress texts; twin of the Rust module. */
import { parseScales, EXPORT_SCALE_LIMIT } from "../🗜️export-scales/🟦️.ts";

/** 📏️ Largest file, or bundle of files, one export hands out: what the segmented download carries after base64. */
export const EXPORT_DOWNLOAD_BYTES = 25_165_824;
/** 📐️ Longest side of a raster export. PNG and JPEG are painted and written in bands, so they have no pixel limit of their own; the written bytes are limited while they are written. */
export const EXPORT_SIDE_LIMIT = 16_384;
/** 🧠️ Working memory one raster encoder may need. */
export const EXPORT_WORKING_BYTES = 201_326_592;
const ENCODER_PIXELS = 16_777_216;
/** 🌫️ Largest RGBA8 image, with the reach of its effects around it, that blur and shadow are painted in as one piece. */
export const EXPORT_EFFECT_BYTES = 16_777_216;

export type ExportRequest = { readonly format: string; readonly width?: number | null; readonly height?: number | null; readonly scale?: number | null; readonly scales?: string | null; readonly quality?: number | null; readonly dither?: boolean | null; readonly clipboard?: boolean | null };
/** 🗂️ The runs of one request: `scales` are the typed ones, the largest first, so that a refusal comes before any file is finished; `single` the plain scale otherwise. */
export type ExportPlan = { readonly scales: readonly number[]; readonly single: number | null };
export type ExportPlanned = { readonly plan: ExportPlan } | { readonly refusal: string };

export const exportRuns = (plan: ExportPlan): number => Math.max(1, plan.scales.length);
export const runScale = (plan: ExportPlan, run: number): number | null => (plan.scales.length === 0 ? (run === 0 ? plan.single : null) : (plan.scales[run] ?? null));
export const rasterFormat = (format: string): boolean => ["png", "jpg", "webp", "gif"].includes(format);

/** 📐️ Whether the encoder of a raster format takes this size. */
export function rasterFits(format: string, width: number, height: number): boolean {
  if (![width, height].every((side) => Number.isInteger(side) && side >= 1 && side <= EXPORT_SIDE_LIMIT)) return false;
  const pixels = width * height;
  if (format === "png" || format === "jpg") return true;
  if (format === "webp") return pixels <= ENCODER_PIXELS && pixels * 13 + 2_097_152 <= EXPORT_WORKING_BYTES;
  if (format === "gif") return pixels <= ENCODER_PIXELS && pixels * 4 + 8_388_608 <= EXPORT_WORKING_BYTES;
  return false;
}

/** 🔭️ The largest scale in hundredths, up to the typed limit, whose image of `world` the format takes. */
export function largestFittingScale(format: string, world: readonly [number, number]): number | null {
  const side = (length: number, scale: number) => Math.max(1, Math.ceil(length * scale - 1e-9));
  let low = 0;
  let high = EXPORT_SCALE_LIMIT * 100;
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (rasterFits(format, side(world[0], middle / 100), side(world[1], middle / 100))) low = middle;
    else high = middle - 1;
  }
  return low > 0 ? low / 100 : null;
}

/** 🌫️ Whether an image whose effects reach `spread` pixels beyond their content is painted in one piece. */
export const effectsFit = (width: number, height: number, spread: number): boolean => spread <= 0 || (width + 2 * spread) * (height + 2 * spread) * 4 <= EXPORT_EFFECT_BYTES;

/** 🌫️ The largest scale in hundredths, below `scale`, at which the effects of an image refused at `scale` fit. `depth` is how many effect scopes are nested; each may round its reach up by three pixels. */
export function largestEffectScale(width: number, height: number, scale: number, spread: number, depth: number): number | null {
  if (!(scale > 0) || !Number.isFinite(scale) || !(spread >= 0) || !Number.isFinite(spread)) return null;
  const fits = (hundredths: number) => {
    const ratio = hundredths / 100 / scale;
    const side = (length: number) => Math.max(1, Math.ceil(length * ratio));
    return effectsFit(side(width), side(height), spread * ratio + 3 * depth);
  };
  let low = 0;
  let high = Math.floor(Math.min(scale, EXPORT_SCALE_LIMIT) * 100);
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (fits(middle)) low = middle;
    else high = middle - 1;
  }
  return low > 0 ? low / 100 : null;
}

const refused = (reason: string): ExportPlanned => ({ refusal: `drawing.export.${reason}` });

/** 🧾️ Refuses options a format does not take and reads the typed scales. */
export function planExport(request: ExportRequest): ExportPlanned {
  const { format, quality } = request;
  if (quality != null) {
    if (!(Number.isInteger(quality) && quality >= 1 && quality <= 100)) return refused("quality-range");
    if (format !== "jpg") return refused("quality-format");
  }
  if (request.dither && format !== "gif") return refused("dither-format");
  const single = request.scale ?? null;
  if (request.scales == null) return { plan: { scales: [], single } };
  if (!rasterFormat(format)) return refused("scales-format");
  if (single !== null || request.width != null || request.height != null) return refused("scales-conflict");
  const parsed = parseScales(request.scales);
  if ("refusal" in parsed) return refused(`scales-${parsed.refusal === "tooMany" ? "many" : parsed.refusal}`);
  if (request.clipboard && parsed.scales.length > 1) return refused("scales-clipboard");
  return { plan: { scales: [...parsed.scales].reverse(), single } };
}

/** 🚦️ Checks every run against the encoder before the first one starts. `world` is the exported extent in document units. */
export function checkSizes(request: ExportRequest, plan: ExportPlan, world: readonly [number, number]): string | null {
  if (!rasterFormat(request.format)) return null;
  for (let run = 0; run < exportRuns(plan); run++) {
    const scale = runScale(plan, run) ?? 1;
    const side = (given: number | null | undefined, length: number) => given ?? Math.max(1, Math.ceil(length * scale - 1e-9));
    if (!rasterFits(request.format, side(request.width, world[0]), side(request.height, world[1]))) return "drawing.export.raster-size";
  }
  return null;
}

/** 📢️ The progress text of run `run` (from 0) of `runs`, empty for a single run. */
export function runPreview(run: number, runs: number): string {
  return runs < 2 || runs > 8 || run < 0 || run >= runs ? "" : RUN_PREVIEWS[(runs * (runs - 1)) / 2 - 1 + run]!;
}

/** 🗳️ What the export section of the inspector holds, kept as `name:value` panel settings. */
export type ExportSettings = { readonly format: string; readonly quality: number; readonly scales: string; readonly dither: boolean };
export const EXPORT_PANEL_FORMATS = ["png", "jpg", "webp", "gif", "svg", "pdf", "eps", "dxf", "dwg", "txt", "json"] as const;
export const EXPORT_DEFAULT_QUALITY = 90;

function setting(name: string, value: string): boolean {
  if (name === "exportFormat") return (EXPORT_PANEL_FORMATS as readonly string[]).includes(value);
  if (name === "exportQuality") return /^\d+$/.test(value) && Number(value) >= 1 && Number(value) <= 100;
  if (name === "exportScales") return !("refusal" in parseScales(value));
  return name === "exportDither" && (value === "true" || value === "false");
}

const split = (id: string): [string, string] => {
  const at = id.indexOf(":");
  return at < 0 ? [id, ""] : [id.slice(0, at), id.slice(at + 1)];
};

/** 📖️ The settings named by `ids`; an unknown or invalid one is ignored. */
export function exportSettings(ids: readonly string[]): ExportSettings {
  const settings = { format: "png", quality: EXPORT_DEFAULT_QUALITY, scales: "1", dither: false };
  for (const [name, value] of ids.map(split).filter(([name, value]) => setting(name, value))) {
    if (name === "exportFormat") settings.format = value;
    else if (name === "exportQuality") settings.quality = Number(value);
    else if (name === "exportScales") settings.scales = value;
    else settings.dither = value === "true";
  }
  return settings;
}

/** 💾️ `settings` with `name` set to `value`; `null` refuses the value. */
export function chooseExportSetting(settings: readonly string[], name: string, value: string): string[] | null {
  const trimmed = value.trim();
  return setting(name, trimmed) ? [...settings.filter((id) => !id.startsWith(`${name}:`)), `${name}:${trimmed}`] : null;
}

const RUN_PREVIEWS: readonly string[] = [
  '{"en":"Export 1 of 2","de":"Export 1 von 2"}',
  '{"en":"Export 2 of 2","de":"Export 2 von 2"}',
  '{"en":"Export 1 of 3","de":"Export 1 von 3"}',
  '{"en":"Export 2 of 3","de":"Export 2 von 3"}',
  '{"en":"Export 3 of 3","de":"Export 3 von 3"}',
  '{"en":"Export 1 of 4","de":"Export 1 von 4"}',
  '{"en":"Export 2 of 4","de":"Export 2 von 4"}',
  '{"en":"Export 3 of 4","de":"Export 3 von 4"}',
  '{"en":"Export 4 of 4","de":"Export 4 von 4"}',
  '{"en":"Export 1 of 5","de":"Export 1 von 5"}',
  '{"en":"Export 2 of 5","de":"Export 2 von 5"}',
  '{"en":"Export 3 of 5","de":"Export 3 von 5"}',
  '{"en":"Export 4 of 5","de":"Export 4 von 5"}',
  '{"en":"Export 5 of 5","de":"Export 5 von 5"}',
  '{"en":"Export 1 of 6","de":"Export 1 von 6"}',
  '{"en":"Export 2 of 6","de":"Export 2 von 6"}',
  '{"en":"Export 3 of 6","de":"Export 3 von 6"}',
  '{"en":"Export 4 of 6","de":"Export 4 von 6"}',
  '{"en":"Export 5 of 6","de":"Export 5 von 6"}',
  '{"en":"Export 6 of 6","de":"Export 6 von 6"}',
  '{"en":"Export 1 of 7","de":"Export 1 von 7"}',
  '{"en":"Export 2 of 7","de":"Export 2 von 7"}',
  '{"en":"Export 3 of 7","de":"Export 3 von 7"}',
  '{"en":"Export 4 of 7","de":"Export 4 von 7"}',
  '{"en":"Export 5 of 7","de":"Export 5 von 7"}',
  '{"en":"Export 6 of 7","de":"Export 6 von 7"}',
  '{"en":"Export 7 of 7","de":"Export 7 von 7"}',
  '{"en":"Export 1 of 8","de":"Export 1 von 8"}',
  '{"en":"Export 2 of 8","de":"Export 2 von 8"}',
  '{"en":"Export 3 of 8","de":"Export 3 von 8"}',
  '{"en":"Export 4 of 8","de":"Export 4 von 8"}',
  '{"en":"Export 5 of 8","de":"Export 5 von 8"}',
  '{"en":"Export 6 of 8","de":"Export 6 von 8"}',
  '{"en":"Export 7 of 8","de":"Export 7 von 8"}',
  '{"en":"Export 8 of 8","de":"Export 8 von 8"}',
];
