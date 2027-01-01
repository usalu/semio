/** 🎚️ Bounded window-scoped media ports over the unchanged app-channel wire. */
const MARKER = "#window-config=";
const MAX_BYTES = 4096;
const MAX_WINDOW_BYTES = 2048;
const MAX_U64 = 18446744073709551615n;
const encoder = new TextEncoder();
const boundedBytes = (text: string, maximum: number): boolean => text.length <= maximum && !/\p{Cs}/u.test(text) && encoder.encode(text).length <= maximum;
const validWindow = (window: string): boolean => window.length > 0 && boundedBytes(window, MAX_WINDOW_BYTES) && [...window].length <= 512 && !/\p{Cc}/u.test(window);

/** 🧭️ Parses an ordinary or window-qualified media output port. */
export function parseMediaExportPort(input: string): { port: string; windowId: string | null; generation: bigint | null } {
  if (input.length === 0 || !boundedBytes(input, MAX_BYTES)) throw Error("media-export.port-length");
  const marker = input.indexOf(MARKER);
  if (marker < 0) return { port: input, windowId: null, generation: null };
  const port = input.slice(0, marker), suffix = input.slice(marker + MARKER.length), split = suffix.indexOf(":");
  if (port.length === 0 || split < 0) throw Error("media-export.scope");
  const raw = suffix.slice(0, split), windowId = suffix.slice(split + 1);
  if (raw.length > 20 || !/^(0|[1-9][0-9]*)$/u.test(raw)) throw Error("media-export.generation");
  const generation = BigInt(raw);
  if (generation > MAX_U64 || generation.toString() !== raw || !validWindow(windowId)) throw Error("media-export.scope");
  return { port, windowId, generation };
}

/** 📎️ Qualifies a declared port with its exact owning window and configuration generation. */
export function qualifyMediaExportPort(port: string, windowId: string, generation: bigint): string {
  if (port.length === 0 || !boundedBytes(port, MAX_BYTES) || port.includes(MARKER) || !validWindow(windowId) || typeof generation !== "bigint" || generation < 0n || generation > MAX_U64) throw Error("media-export.scope");
  const output = port + MARKER + generation.toString() + ":" + windowId;
  if (!boundedBytes(output, MAX_BYTES)) throw Error("media-export.port-length");
  return output;
}
