/** 🧵️ Builds and writes one asset model away from the UI thread. */
import type { Asset, Text } from "@teaching/staffage";
import type { SpatialExportFormat } from "../../../📤️downloads/🟦️.ts";
import { exportSpatial, type SpatialExportOptions } from "../🟦️.ts";

self.onmessage = async (event: MessageEvent<{ asset: Asset; format: SpatialExportFormat; options: SpatialExportOptions }>): Promise<void> => {
  try {
    let last = "";
    const result = await exportSpatial(event.data.asset, event.data.format, event.data.options, { progress: (done, total, label) => { const key = `${done}/${total}/${label.en}`; if (key !== last) { last = key; self.postMessage({ type: "progress", done, total, label }); } } });
    self.postMessage({ type: "done", result }, { transfer: [result.bytes.buffer as ArrayBuffer] });
  } catch (error) {
    const source = error instanceof Error ? error : new Error(String(error));
    const reason = "reason" in source ? (source as Error & { reason: Text }).reason : undefined;
    self.postMessage({ type: "error", name: source.name, message: source.message, ...(reason === undefined ? {} : { reason }) });
  }
};
