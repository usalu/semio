/** 🗜️ Compiles a published component core from its response: gzip is recognised by its magic bytes, so a payload the server already inflated through `content-encoding` compiles too. Self-contained, because the shard worker carries its text. */
export async function compilePublishedCoreModuleV1(response: Response, url: string, memoryBytes: number | undefined, grantMemory: (body: ReadableStream<Uint8Array>, maximum: number) => ReadableStream<Uint8Array>): Promise<WebAssembly.Module> {
  if (!response.ok || !response.body) throw new Error("Component core fetch failed (" + response.status + "): " + url);
  const reader = response.body.getReader();
  const prefix: Uint8Array[] = [];
  let ended = false;
  const cancel = async (reason: unknown) => {
    if (ended) return;
    ended = true;
    try { await reader.cancel(reason); } finally { reader.releaseLock(); }
  };
  const read = async () => {
    try {
      const next = await reader.read();
      if (next.done && !ended) {
        ended = true;
        reader.releaseLock();
      }
      return next;
    } catch (error) {
      await cancel(error).catch(() => undefined);
      throw error;
    }
  };
  let first: number | undefined, second: number | undefined;
  while (second === undefined && !ended) {
    const { value } = await read();
    if (!value?.length) continue;
    prefix.push(value);
    if (first === undefined) {
      first = value[0];
      second = value[1];
    } else second = value[0];
  }
  const replay = new ReadableStream<Uint8Array>({
    start(controller) { for (const chunk of prefix.splice(0)) controller.enqueue(chunk); },
    async pull(controller) {
      if (ended) { controller.close(); return; }
      const next = await read();
      if (next.done) controller.close();
      else controller.enqueue(next.value);
    },
    cancel,
  });
  try {
    const body = first === 0x1f && second === 0x8b ? replay.pipeThrough(new DecompressionStream("gzip") as unknown as ReadableWritablePair<Uint8Array, Uint8Array>) : replay;
    const wasm = memoryBytes === undefined ? body : grantMemory(body, memoryBytes);
    return await WebAssembly.compileStreaming(new Response(wasm, { headers: { "content-type": "application/wasm" } }));
  } catch (error) {
    await cancel(error).catch(() => undefined);
    throw error;
  }
}
