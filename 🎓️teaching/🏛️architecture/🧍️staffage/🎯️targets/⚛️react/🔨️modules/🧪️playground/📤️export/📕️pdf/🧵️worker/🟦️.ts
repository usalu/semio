/** 🧵️ Writes the composed vector PDF away from the browser's main thread. */
import { writePdfComposition } from "@teaching/staffage";
import type { DrawingScene, PdfPlacement } from "@teaching/staffage";

self.onmessage = (event: MessageEvent<{ page: DrawingScene; parts: readonly PdfPlacement[] }>): void => {
  try {
    const bytes = writePdfComposition(event.data.page, event.data.parts);
    const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
    self.postMessage({ type: "done", bytes: buffer }, { transfer: [buffer] });
  } catch (error) { self.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) }); }
};
