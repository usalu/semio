/** 🚦 Emits the existing packed-load failure event for a failed manifest in the exact sealed worker. */
import { createHash } from "node:crypto";
export const beforeSha256 = "a2c2a4084bde2499d5cabd32b4f4d1ab6c1b31a6888bdde1df5611c7e6f70550";
export const afterSha256 = "eb606332dc8d0f1341d4a851bf4b4320c38e0799856f839a8f2ced8e488dd53b";
const oldText = "const files = await interruptible(manifest, controller.signal);";
const newText = 'const files = await interruptible(manifest, controller.signal).catch((error) => { if (!controller.signal.aborted) { try { channel?.postMessage({ kind: "load", file: path.slice(directory.length), stage: "failed", loadedBytes: 0, totalBytes: 0, unpackedBytes: 0, sizeBytes: 0, code: error?.code ?? "network", part: error?.part }); } catch {} } throw error; });';
const hash = source => createHash("sha256").update(source).digest("hex");
export function manifestNoticeOverlay(source) {
  if (hash(source) !== beforeSha256 || source.split(oldText).length !== 2) throw Error("sealed worker baseline or manifest anchor mismatch");
  const result = source.replace(oldText, newText);
  if (hash(result) !== afterSha256) throw Error("manifest notice output hash mismatch");
  return result;
}
