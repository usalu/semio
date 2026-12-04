import { createHash } from "node:crypto";

export function preloadReceipt(encoded, expected) {
  if (typeof encoded !== "string" || typeof expected !== "string") throw new Error("Missing preload capture");
  const bytes = Buffer.from(encoded, "base64");
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const content = bytes.toString("utf8");
  if (bytes.toString("base64") !== encoded || !Buffer.from(content, "utf8").equals(bytes) || sha256 !== expected) throw new Error("Preload capture mismatch");
  return { content, sha256 };
}
