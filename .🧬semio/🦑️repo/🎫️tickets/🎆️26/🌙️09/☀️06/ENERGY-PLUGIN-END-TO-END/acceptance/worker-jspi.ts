/** 🧵️ Probes JSPI in an independent dedicated module worker in the current page. */
export async function probeWorkerJspi(timeoutMs: number): Promise<{suspending: boolean; promising: boolean}> {
  const source = `self.postMessage({suspending: typeof WebAssembly.Suspending === "function", promising: typeof WebAssembly.promising === "function"});`;
  const url = URL.createObjectURL(new Blob([source], {type: "text/javascript"}));
  let worker: Worker | undefined;
  try {
    worker = new Worker(url, {type: "module"});
    const active = worker;
    return await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("Module worker JSPI probe timed out")), timeoutMs);
      active.onmessage = event => {clearTimeout(timer); resolve(event.data);};
      active.onerror = event => {clearTimeout(timer); reject(new Error(`Module worker JSPI probe failed: ${event.message}`));};
      active.onmessageerror = () => {clearTimeout(timer); reject(new Error("Module worker JSPI probe sent an unreadable message"));};
    });
  } finally {
    worker?.terminate();
    URL.revokeObjectURL(url);
  }
}
