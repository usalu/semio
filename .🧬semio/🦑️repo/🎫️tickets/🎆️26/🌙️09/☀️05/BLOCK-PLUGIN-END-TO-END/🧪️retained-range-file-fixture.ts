import { beginCurrentByteFileReadV1 } from "@semio-tech/framework/browser-bundle/document-query";
import { writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { shellSegmentedDownloadSinkFactory } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { deliverRetainedByteRangeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🪣️retained-range/🟦️.ts";

const blobs = browserBlobStore({ factory: indexedDB });
if (typeof document === "undefined") {
  globalThis.addEventListener("message", async ({ data }: MessageEvent<{ id: number; hash: string }>) => {
    try {
      const row = await blobs.get(data.hash);
      globalThis.postMessage({ id: data.id, bytes: row?.bytes });
    } catch (error) {
      globalThis.postMessage({ id: data.id, error: String(error) });
    }
  });
} else {
  const waiters = new Map<number, PromiseWithResolvers<Uint8Array | undefined>>();
  const reader = new Worker("/fixture.js", { type: "module" });
  reader.addEventListener("message", ({ data }) => {
    const waiter = waiters.get(data.id);
    waiters.delete(data.id);
    if (data.error !== undefined) waiter?.reject(Error(data.error));
    else waiter?.resolve(data.bytes);
  });
  const button = document.querySelector("button")!, progress = document.querySelector("progress")!;
  const source = await fetch("/glb");
  const offset = Number(source.headers.get("source-offset")), length = Number(source.headers.get("source-length"));
  const body = new Uint8Array(await source.arrayBuffer());
  const file = await writeByteFile(body.length, async (from, to) => body.slice(from, to), async batch => {
    await blobs.pin("local-browser-proof", batch.map(blob => ({ ...blob, mediaType: "application/octet-stream" })));
  });
  const reference = `${file.root}:${file.byteSize}b`, url = "semio-blob:" + reference, revision = "5a".repeat(32);
  const plan = JSON.stringify({ version: 1, revision, url, offset: String(offset), length: String(length) });
  const control = { signal: new AbortController().signal, active: () => true };
  let sequence = 0;
  button.disabled = false;
  button.onclick = async () => {
    button.disabled = true;
    try {
      await deliverRetainedByteRangeV1("exact.sbrep", "application/octet-stream", plan, {
        ...control,
        beginRead: expected => beginCurrentByteFileReadV1(async name => JSON.stringify({
          version: 1, generation: "7", incarnation: "4", revision, references: name === "identity" ? [] : [reference],
        }), async hash => {
          const id = ++sequence, waiter = Promise.withResolvers<Uint8Array | undefined>();
          waiters.set(id, waiter);
          reader.postMessage({ id, hash });
          return waiter.promise;
        }, control, expected),
        progress: (done, total) => { progress.max = total; progress.value = done; },
        sinkFactory: shellSegmentedDownloadSinkFactory,
      });
      button.dataset.workerReads = String(sequence);
    } finally { reader.terminate(); }
  };
}
