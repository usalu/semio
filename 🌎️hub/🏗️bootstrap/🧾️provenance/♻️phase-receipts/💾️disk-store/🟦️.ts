/** 💾️ Durable phase store: one receipt and one output file per phase under a private directory, written output first and receipt last,
 * so a receipt on disk always names a complete output; one live owner at a time through a pid lease directory.
 * @see ../🟦️.ts
 */
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync, openSync, closeSync, fsyncSync } from "node:fs";
import { join } from "node:path";
import { phaseMessageBothV1 } from "../🌐️messages/🟦️.ts";
import type { PhaseStoreV1 } from "../🟦️.ts";

export type DiskPhaseStoreV1 = PhaseStoreV1 & Readonly<{ discard(): void }>;

const fileName = (phase: string) => [...Buffer.from(phase)].map(byte => (byte >= 0x61 && byte <= 0x7a) || (byte >= 0x30 && byte <= 0x39) || byte === 0x2d ? String.fromCharCode(byte) : `_${byte.toString(16).padStart(2, "0")}`).join("");
const read = (path: string): Buffer | null => { try { return readFileSync(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; } };
const alive = (pid: number): boolean => { try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; } };
function writeAtomic(path: string, bytes: Uint8Array): void {
  const temporary = `${path}.${process.pid}.tmp`, handle = openSync(temporary, "w", 0o600);
  try { writeFileSync(handle, bytes); fsyncSync(handle); } finally { closeSync(handle); }
  renameSync(temporary, path);
}

/** 🗄️ Opens the store of one frozen generation below `root`; the lease is a directory owned by this process id, taken over when its owner is dead. */
export function diskPhaseStoreV1(root: string): DiskPhaseStoreV1 {
  const lease = join(root, "lease");
  const receiptPath = (phase: string) => join(root, `${fileName(phase)}.receipt.json`), outputPath = (phase: string) => join(root, `${fileName(phase)}.output`);
  const acquire = (): void => {
    mkdirSync(root, { recursive: true, mode: 0o700 });
    for (let attempt = 0; attempt < 2; attempt++) {
      try { mkdirSync(lease, { mode: 0o700 }); writeFileSync(join(lease, "owner"), String(process.pid)); return; } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
        const owner = Number(read(join(lease, "owner"))?.toString() ?? "0");
        if (owner > 0 && alive(owner)) throw new Error(phaseMessageBothV1("lease-held", String(owner)));
        rmSync(lease, { recursive: true, force: true });
      }
    }
    throw new Error(phaseMessageBothV1("lease-held", "?"));
  };
  return Object.freeze({
    readReceipt: async phase => read(receiptPath(phase))?.toString("utf8") ?? null,
    readOutput: async phase => { const bytes = read(outputPath(phase)); return bytes === null ? null : new Uint8Array(bytes); },
    writeReceipt: async (phase, text, output) => { mkdirSync(root, { recursive: true, mode: 0o700 }); rmSync(receiptPath(phase), { force: true }); writeAtomic(outputPath(phase), output); writeAtomic(receiptPath(phase), Buffer.from(text, "utf8")); },
    withLease: async work => { acquire(); try { return await work(); } finally { rmSync(lease, { recursive: true, force: true }); } },
    discard: () => rmSync(root, { recursive: true, force: true }),
  });
}
