/** 🧵️ Encodes one playground scene away from the browser's main thread. */
import { encodePlaygroundModel } from "../⚙️encode/🟦️.ts";
import type { ModelDocument } from "../../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { PlaygroundModelFormat } from "../🟦️.ts";
import type { ModelExportRange } from "../⚙️encode/🟦️.ts";

self.onmessage = (event: MessageEvent<{ readonly document: ModelDocument; readonly format: PlaygroundModelFormat; readonly scene?: string; readonly variant?: string; readonly stillTimeS?: number; readonly range?: ModelExportRange }>): void => {
  try {
    const { document, format, scene, variant, stillTimeS, range } = event.data;
    const bytes = encodePlaygroundModel(document, format, { scene, variant, stillTimeS, range, report: (fraction) => self.postMessage({ type: "progress", fraction }) });
    const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
    self.postMessage({ type: "done", bytes: buffer }, { transfer: [buffer] });
  } catch (error) {
    self.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) });
  }
};
