/** 🔁️ How the deformation playback clock wraps when the phase leaves `0..=1`. */
export type FemLoopMode = "loop" | "pingPong" | "once";
/** 〰️ The curve the phase is read through before it scales the deformation. */
export type FemWaveform = "ramp" | "sine";
/** 🎛️ Durable playback settings of one FEM results window (2D and 3D alike). */
export interface FemPlaybackSettings {
  speed: number;
  loopMode: FemLoopMode;
  waveform: FemWaveform;
}
const KEYS = ["speed", "loopMode", "waveform"] as const;
const finite = (value: unknown, at: string): number => { if (typeof value !== "number" || !Number.isFinite(value)) throw new TypeError(`${at} must be finite`); return value; };
const positive = (value: unknown, at: string): number => { const result = finite(value, at); if (result <= 0) throw new TypeError(`${at} must be positive`); return result; };
/** 🔁️ Admits one loop mode from an external value. */
export function parseFemLoopMode(value: unknown): FemLoopMode {
  if (value !== "loop" && value !== "pingPong" && value !== "once") throw new TypeError("Unknown FEM loop mode");
  return value;
}
/** 〰️ Admits one waveform from an external value. */
export function parseFemWaveform(value: unknown): FemWaveform {
  if (value !== "ramp" && value !== "sine") throw new TypeError("Unknown FEM waveform");
  return value;
}
/** 🎛️ Admits durable playback settings from an external value; `at` names their place in the enclosing record. */
export function parseFemPlaybackSettings(value: unknown, at = "$.animation"): FemPlaybackSettings {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`${at} must be an object`);
  const row = value as Record<string, unknown>;
  for (const key of Object.keys(row)) if (!(KEYS as readonly string[]).includes(key)) throw new TypeError(`${at}.${key} is unknown`);
  for (const key of KEYS) if (!(key in row)) throw new TypeError(`${at}.${key} is required`);
  return { speed: positive(row.speed, `${at}.speed`), loopMode: parseFemLoopMode(row.loopMode), waveform: parseFemWaveform(row.waveform) };
}
