import { createHash } from "node:crypto";

/** 🧷️ Fingerprint each publicly rendered pin after requiring exact 64-by-64 coverage. */
export function bitmapPinProjection(json: string | null): string | null {
  try {
    const layers: unknown = JSON.parse(json ?? "null");
    if (!Array.isArray(layers)) return null;
    const pins = new Map<number, unknown>();
    for (const layer of layers) {
      if (!layer || typeof layer !== "object" || typeof layer.id !== "string") continue;
      const match = /^out-pin-(\d+)-(\d+)$/u.exec(layer.id);
      if (!match) continue;
      const x = Number(match[1]), y = Number(match[2]);
      if (x >= 64 || y >= 64 || pins.has(y * 64 + x)) return null;
      pins.set(y * 64 + x, layer);
    }
    if (pins.size !== 4096) return null;
    return createHash("sha256").update(JSON.stringify([...pins].sort((a, b) => a[0] - b[0]))).digest("hex");
  } catch { return null; }
}
