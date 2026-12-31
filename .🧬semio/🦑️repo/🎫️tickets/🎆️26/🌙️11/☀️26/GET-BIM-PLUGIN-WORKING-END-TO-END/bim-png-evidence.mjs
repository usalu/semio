import { decodePngImage } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🟦️.ts";

export const PNG_EVIDENCE_MAX_BYTES_V1 = 64 * 1024 * 1024;
const grant = { maximumItems: 65536, maximumCopyBytes: 268435456, maximumCapacityBytes: 67108864, maximumReleaseBytes: 0, maximumDepth: 1 };

/** 🖼️ Fully decodes one bounded screenshot with cancellable, yielding repository PNG work. */
export async function validatePngEvidenceV1(bytes, signal) {
  try {
    await decodePngImage({ data: bytes, maxPixels: 16777216, maxBytes: PNG_EVIDENCE_MAX_BYTES_V1, maxChunks: 4096 }, { workGrant: grant, workBudget: 65536, signal });
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new Error("Invalid PNG screenshot", { cause: error });
  }
}
