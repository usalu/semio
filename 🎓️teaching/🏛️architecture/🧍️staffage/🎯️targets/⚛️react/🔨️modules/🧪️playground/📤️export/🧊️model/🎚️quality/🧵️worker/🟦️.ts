/** 🧵️ Prepares and encodes fine geometry off the main thread. */
import { preparePlayground, type PlaygroundPreparation } from "../../../../🧊️model/🏭️prepare/🟦️.ts";
import { prepareModel } from "../../../../../🧊️spatial/🏭️prepare/🟦️.ts";
import { encodePlaygroundModel, type ModelExportRange } from "../../⚙️encode/🟦️.ts";

self.onmessage = (event: MessageEvent<{ readonly source: PlaygroundPreparation; readonly format: "glb" | "fbx"; readonly scene?: string; readonly variant?: string; readonly stillTimeS?: number; readonly range?: ModelExportRange }>): void => {
  void (async () => {
    try {
      const { source, format, scene, variant, stillTimeS, range } = event.data;
      const document = await preparePlayground(source, { progress: (fraction) => self.postMessage({ type: "progress", fraction: fraction * 0.8 }) }, (asset, request, control) => prepareModel(asset, { ...request, geometryQuality: "fine" }, control));
      const bytes = encodePlaygroundModel(document, format, { scene, variant, stillTimeS, range, report: (fraction) => self.postMessage({ type: "progress", fraction: 0.8 + fraction * 0.2 }) });
      const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
      self.postMessage({ type: "done", bytes: buffer }, { transfer: [buffer] });
    } catch (error) {
      self.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) });
    }
  })();
};
