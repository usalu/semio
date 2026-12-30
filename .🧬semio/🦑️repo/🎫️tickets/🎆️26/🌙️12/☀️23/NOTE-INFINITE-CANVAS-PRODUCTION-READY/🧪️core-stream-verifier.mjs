/** 🧪️ Ticket-only core verifier: the caller provides an incremental hash port. */
export async function verifyAndCompileCore(source, expected, hashFactory, signal, metrics) {
  const valid = value => Number.isSafeInteger(value) && value >= 0;
  if (!valid(expected.compressedBytes) || !valid(expected.decodedBytes) || !/^[a-f0-9]{64}$/.test(expected.compressedSha256) || !/^[a-f0-9]{64}$/.test(expected.decodedSha256)) throw Error("invalid expected core identity");
  const hex = bytes => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
  let verifiedCompressed = false, verifiedDecoded = false;
  function guard(kind, length, digest) {
    const hash = hashFactory(); let count = 0;
    return new TransformStream({
      transform(chunk, controller) {
        if (!(chunk instanceof Uint8Array)) throw Error(kind + " chunk type");
        metrics[kind + "MaxChunk"] = Math.max(metrics[kind + "MaxChunk"], chunk.byteLength);
        count += chunk.byteLength;
        if (!Number.isSafeInteger(count) || count > length) throw Error(kind + " overrun");
        hash.update(chunk);
        controller.enqueue(chunk);
        metrics[kind + "MaxQueued"] = Math.max(metrics[kind + "MaxQueued"], 1 - controller.desiredSize);
      },
      flush() {
        if (count !== length || hex(hash.digest()) !== digest) throw Error(kind + " identity mismatch");
        if (kind === "compressed") verifiedCompressed = true; else verifiedDecoded = true;
      },
    }, { highWaterMark: 1 }, { highWaterMark: 1 });
  }
  signal.throwIfAborted();
  const reader = source.getReader();
  let retirement;
  const retire = reason => retirement ??= reader.cancel(reason);
  const abort = () => { void retire(signal.reason).catch(() => {}); };
  signal.addEventListener("abort", abort, { once: true });
  const owned = new ReadableStream({
    async pull(controller) { try { const result = await reader.read(); if (result.done) controller.close(); else controller.enqueue(result.value); } catch (error) { controller.error(error); } },
    cancel(reason) { return retire(reason); },
  }, { highWaterMark: 1 });
  try {
    signal.throwIfAborted();
    const compressed = owned.pipeThrough(guard("compressed", expected.compressedBytes, expected.compressedSha256), { signal });
    const decoded = compressed.pipeThrough(new DecompressionStream("gzip"), { signal });
    const checked = decoded.pipeThrough(guard("decoded", expected.decodedBytes, expected.decodedSha256), { signal });
    const module = await WebAssembly.compileStreaming(new Response(checked, { headers: { "Content-Type": "application/wasm" } }));
    signal.throwIfAborted();
    if (!verifiedCompressed || !verifiedDecoded) throw Error("verification did not finish");
    return module;
  } catch (error) {
    try { await retire(error); } catch (cleanup) { throw new AggregateError([error, cleanup], "core source cleanup unconfirmed"); }
    throw error;
  } finally {
    signal.removeEventListener("abort", abort);
    if (retirement) await retirement.catch(() => {});
    reader.releaseLock();
  }
}
