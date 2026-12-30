/** 🧪️ Compares fully prefetched and ordered bounded Wasm compilation behind the same integrity checks. */
import { readStaticSitePartV1, type StaticSitePart } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";

type FetchPart = (part: StaticSitePart, signal: AbortSignal) => Promise<Response>;
type Phase = "first-verified" | "transfer-verified" | "decode-start" | "compile-complete";
type PartResult = { ok: true; blob: Blob } | { ok: false; error: unknown };

/** 🔬️ Compiles one authenticated gzip stream without exposing a partial module or instantiating it. */
export async function compileVerifiedGzipParts(
  parts: readonly StaticSitePart[],
  read: FetchPart,
  signal: AbortSignal,
  mode: "prefetch" | "overlap",
  phase: (phase: Phase) => void = () => {},
): Promise<WebAssembly.Module> {
  if (parts.length === 0 || (mode === "prefetch" && parts.length > 2)) throw Error("Invalid benchmark part count");
  signal.throwIfAborted();
  const controller = new AbortController();
  const operation = AbortSignal.any([signal, controller.signal]);
  let verified = 0;
  const verify = async (part: StaticSitePart) => {
    const blob = await readStaticSitePartV1(part, await read(part, operation), undefined, globalThis.crypto, operation);
    if (++verified === 1) phase("first-verified");
    if (verified === parts.length) phase("transfer-verified");
    return blob;
  };
  const pending = new Map<number, Promise<PartResult>>();
  const schedule = (index: number) => {
    const part = parts[index];
    if (!part || pending.has(index)) return;
    pending.set(index, verify(part).then(blob => ({ ok: true, blob }), error => ({ ok: false, error })));
  };
  schedule(0);
  schedule(1);
  async function* ordered() {
    for (let index = 0; index < parts.length; index++) {
      operation.throwIfAborted();
      const part = await pending.get(index);
      pending.delete(index);
      if (!part?.ok) throw part?.error ?? Error("Missing benchmark part");
      if (mode === "overlap") schedule(index + 2);
      const reader = part.blob.stream().getReader();
      try {
        for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) {
          operation.throwIfAborted();
          yield chunk.value;
        }
      } finally {
        await reader.cancel();
        reader.releaseLock();
      }
    }
  }
  const bytes = ordered();
  let started = false;
  const compressed = new ReadableStream<Uint8Array>({
    async pull(stream) {
      const row = await bytes.next();
      if (row.done) stream.close();
      else {
        if (!started) {
          started = true;
          phase("decode-start");
        }
        stream.enqueue(row.value);
      }
    },
    async cancel() {
      controller.abort();
      await bytes.return(undefined);
    },
  }, { highWaterMark: 0 });
  try {
    if (mode === "prefetch") {
      const results = await Promise.all(pending.values());
      for (const result of results) if (!result.ok) throw result.error;
    }
    const decoded = compressed.pipeThrough(new DecompressionStream("gzip"));
    const module = await WebAssembly.compileStreaming(new Response(decoded, { headers: { "Content-Type": "application/wasm" } }));
    operation.throwIfAborted();
    if (verified !== parts.length) throw Error("Compiler finished before the complete input was verified");
    phase("compile-complete");
    return module;
  } finally {
    controller.abort();
    await Promise.all(pending.values());
  }
}
