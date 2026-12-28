/** 🧵️ Serializes a projected playground CAD scene off the main thread. */
import { DwgUnavailableError, writeDwg, writeDxf } from "@teaching/staffage";
import type { ModelScene } from "@teaching/staffage";
import type { PlanarCadFormat, PlanarCadResult } from "../🟦️.ts";

self.onmessage = async (event: MessageEvent<{ scene: ModelScene; format: PlanarCadFormat; title: string }>): Promise<void> => {
  try {
    const { scene, format, title } = event.data;
    const bytes = format === "dwg" ? await writeDwg(scene) : new TextEncoder().encode(writeDxf(scene, title));
    const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
    self.postMessage({ type: "done", bytes: buffer }, { transfer: [buffer] });
  } catch (error) {
    const result: PlanarCadResult = error instanceof DwgUnavailableError
      ? { type: "unavailable", missing: error.missing, reason: error.reason }
      : { type: "error", message: error instanceof Error ? error.message : String(error) };
    self.postMessage(result);
  }
};
