/** 🧵️ Exercises JSPI and raw Deflate in an independent dedicated module worker in the current page. */
export async function probeStartupWorker(
  {timeoutMs, compressed, expected}: {timeoutMs: number; compressed: readonly number[]; expected: readonly number[]},
): Promise<{suspending: boolean; promising: boolean; deflate: boolean}> {
  const source = `(async () => {
    const expected = ${JSON.stringify(expected)};
    let deflate = false;
    try {
      const input = new Blob([Uint8Array.from(${JSON.stringify(compressed)})]).stream();
      const output = new Uint8Array(await new Response(input.pipeThrough(new DecompressionStream("deflate-raw"))).arrayBuffer());
      deflate = output.length === expected.length && output.every((byte, index) => byte === expected[index]);
    } catch {}
    self.postMessage({suspending: typeof WebAssembly.Suspending === "function", promising: typeof WebAssembly.promising === "function", deflate});
  })();`;
  const url = URL.createObjectURL(new Blob([source], {type: "text/javascript"}));
  let worker: Worker | undefined;
  try {
    worker = new Worker(url, {type: "module"});
    const active = worker;
    return await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("Module worker startup probe timed out")), timeoutMs);
      active.onmessage = event => {clearTimeout(timer); resolve(event.data);};
      active.onerror = event => {clearTimeout(timer); reject(new Error(`Module worker startup probe failed: ${event.message}`));};
      active.onmessageerror = () => {clearTimeout(timer); reject(new Error("Module worker startup probe sent an unreadable message"));};
    });
  } finally {
    worker?.terminate();
    URL.revokeObjectURL(url);
  }
}
