import { createHash } from "node:crypto";
import type { CoreReceipt } from "./browser-fingerprint.ts";
import type { Lane } from "./worker-cdp.ts";

export const SMALL_CORE_LIMIT = 64 * 1024;

/** 📥️ Streams large editor cores and reads bounded small bodies after Chromium finishes delivery. */
export async function observeCoreNetwork(lane: Lane, origin: string, expectedSizes: ReadonlyMap<string, number>, received: Map<string, CoreReceipt[]>, pending: Set<Promise<void>>, streamStats: { bufferedBytes: number; streamedBytes: number; smallBytes: number }, redirect: () => void) {
  const active = new Map<string, { receipt: CoreReceipt; hash: ReturnType<typeof createHash>; chunks: Buffer[]; streaming: boolean; done: boolean; size: number }>();
  lane.on("Network.requestWillBeSent", event => {
    const previous = active.get(event.requestId);
    if (previous && event.redirectResponse) {
      previous.receipt.error = "editor core redirected";
      redirect();
      return;
    }
    const source = new URL(event.request.url);
    const name = decodeURIComponent(source.pathname.split("/").at(-1) ?? "");
    const size = expectedSizes.get(name);
    if (source.origin !== origin || size === undefined) return;
    const receipt: CoreReceipt = { url: source.href };
    const attempts = received.get(name) ?? [];
    attempts.push(receipt);
    received.set(name, attempts);
    active.set(event.requestId, { receipt, hash: createHash("sha256"), chunks: [], streaming: false, done: false, size });
  });
  lane.on("Network.responseReceived", event => {
    const entry = active.get(event.requestId);
    if (!entry || entry.receipt.error) return;
    entry.receipt.status = event.response.status;
    entry.receipt.browserStatus = event.response.status;
    if (new URL(event.response.url).origin !== origin || event.response.fromDiskCache || event.response.fromServiceWorker) {
      entry.receipt.error = "editor core response was not a direct official network delivery";
      return;
    }
    if (entry.receipt.status !== 200 || entry.size <= SMALL_CORE_LIMIT) return;
    const task = lane.send("Network.streamResourceContent", { requestId: event.requestId }).then(({ bufferedData }) => {
      if (entry.receipt.error) return;
      const buffered = Buffer.from(bufferedData, "base64");
      streamStats.bufferedBytes += buffered.length;
      entry.hash.update(buffered);
      for (const chunk of entry.chunks) entry.hash.update(chunk);
      entry.chunks.length = 0;
      entry.streaming = true;
      if (entry.done) { entry.receipt.hash = entry.hash.digest("hex"); entry.receipt.fulfilled = true; }
    }).catch(error => { entry.receipt.error = String(error); });
    pending.add(task);
    void task.finally(() => pending.delete(task));
  });
  lane.on("Network.dataReceived", event => {
    const entry = active.get(event.requestId);
    if (!entry || entry.receipt.error || entry.size <= SMALL_CORE_LIMIT) return;
    if (!event.data) {
      if (entry.streaming && event.dataLength > 0) entry.receipt.error = "streamed editor core data missing";
      return;
    }
    const bytes = Buffer.from(event.data, "base64");
    streamStats.streamedBytes += bytes.length;
    if (entry.streaming) entry.hash.update(bytes);
    else entry.chunks.push(bytes);
  });
  lane.on("Network.loadingFinished", event => {
    const entry = active.get(event.requestId);
    if (!entry || entry.receipt.error) return;
    if (entry.done) return;
    entry.done = true;
    if (entry.size <= SMALL_CORE_LIMIT) {
      if (entry.receipt.status !== 200) return;
      const task = lane.send("Network.getResponseBody", { requestId: event.requestId }).then(({ body, base64Encoded }) => {
        if (entry.receipt.error) return;
        if (base64Encoded !== true || typeof body !== "string" || body.length !== 4 * Math.ceil(entry.size / 3) || !/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/u.test(body)) throw new Error("invalid small editor core base64 body");
        const bytes = Buffer.from(body, "base64");
        if (bytes.length !== entry.size || bytes.toString("base64") !== body) throw new Error("small editor core body size or encoding mismatch");
        streamStats.smallBytes += bytes.length;
        entry.receipt.hash = entry.hash.update(bytes).digest("hex");
        entry.receipt.fulfilled = true;
      }).catch(error => { entry.receipt.error = String(error); });
      pending.add(task);
      void task.finally(() => pending.delete(task));
      return;
    }
    if (entry.streaming) { entry.receipt.hash = entry.hash.digest("hex"); entry.receipt.fulfilled = true; }
  });
  lane.on("Network.loadingFailed", event => {
    const entry = active.get(event.requestId);
    if (entry) entry.receipt.error = event.errorText;
  });
  await lane.send("Network.enable");
}
