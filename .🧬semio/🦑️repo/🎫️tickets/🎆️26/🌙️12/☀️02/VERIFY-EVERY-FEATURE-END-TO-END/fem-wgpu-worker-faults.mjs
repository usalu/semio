import { writeFile } from "node:fs/promises";

export async function watchFrameWorkerFaults(page, diagnostics = false) {
  await page.addInitScript(armDiagnostics => {
    if (armDiagnostics) localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    const WorkerConstructor = globalThis.Worker;
    globalThis.semioTestFrameFaults = [];
    globalThis.Worker = class extends WorkerConstructor {
      constructor(url, options) {
        super(url, options);
        if (options?.name !== "semio-frame-worker") return;
        this.addEventListener("message", ({ data }) => {
          if (data?.kind !== "fault" || globalThis.semioTestFrameFaults.length >= 4) return;
          const bytes = data.originalFailure?.bytes;
          globalThis.semioTestFrameFaults.push({
            code: data.code,
            detail: data.detail,
            format: data.originalFailure?.format,
            bytes: bytes instanceof Uint8Array && bytes.length <= 1_048_576 ? Array.from(bytes) : undefined,
          });
        });
      }
    };
  }, diagnostics);
}

export async function saveFrameWorkerFaults(page, output, stem) {
  const faults = await page.evaluate(() => globalThis.semioTestFrameFaults ?? []).catch(() => []);
  const original = [];
  for (const [index, fault] of faults.entries()) {
    const { bytes, ...identity } = fault;
    const name = `${stem}-fault-${index}.pack`;
    if (bytes) await writeFile(new URL(name, output), Uint8Array.from(bytes));
    original.push({ ...identity, artifact: bytes ? name : undefined, size: bytes?.length });
  }
  return original;
}
