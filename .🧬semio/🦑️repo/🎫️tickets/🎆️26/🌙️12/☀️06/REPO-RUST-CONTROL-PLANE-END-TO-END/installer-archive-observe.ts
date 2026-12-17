import { realpath, writeFile } from "node:fs/promises";
import { readPhysicalFileV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";

const chunkBytes = 256 * 1024;

/** ⏳ Allows a fresh bounded observation after a transient scheduler or filesystem interruption. */
export function installerObservationRetryV1(code: string | undefined, elapsedMs: number): boolean {
  return code === "deadline" ? elapsedMs < 120_000 :
    (code === "changed" || code === "ENOENT") && elapsedMs < 10_000;
}

/** 🧷️ Observes completed compiler bytes through the filesystem owner before writing a private copy. */
export async function observeInstallerMemberV1(
  source: string,
  maximumBytes: number,
  signal: AbortSignal,
  expected?: string,
  destination?: string,
) {
  signal.throwIfAborted();
  if (await realpath(source) !== source) throw Error("Physical installer member required");
  const deadline = Date.now() + 30_000;
  const { bytes, claim } = await readPhysicalFileV1(source, {
    maxBytes: maximumBytes,
    maxWork: Math.ceil(maximumBytes / chunkBytes) + 32,
    chunkBytes,
    cancelled: () => signal.aborted,
    remainingMs: () => deadline - Date.now(),
    onProgress: () => {},
  });
  signal.throwIfAborted();
  if (await realpath(source) !== source || expected !== undefined && claim.sha256 !== expected) {
    throw Error("Installer member changed or did not match its recorded digest");
  }
  if (destination !== undefined) await writeFile(destination, bytes, { flag: "wx", mode: 0o600 });
  return { bytes, claim };
}
