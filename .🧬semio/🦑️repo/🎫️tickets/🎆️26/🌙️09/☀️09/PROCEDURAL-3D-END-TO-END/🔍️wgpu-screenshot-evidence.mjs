import { createHash } from "node:crypto";

/** 🖼️ Records the exact screenshot bytes without asserting their visual contents. */
export function screenshotEvidence(path, bytes) {
  return {path,bytes:bytes.byteLength,sha256:createHash("sha256").update(bytes).digest("hex")};
}
