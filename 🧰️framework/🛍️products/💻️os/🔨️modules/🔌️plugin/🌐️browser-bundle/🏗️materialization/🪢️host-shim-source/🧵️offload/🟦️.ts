/** 🧵️ The browser side of the actor world's `offload` imports: up to four nested workers run a plugin's pure tasks in the
 * core module `offload.wasm` beside its component. No shared memory: input and answer are transferred buffers. Both
 * functions are inlined into the generated host shim by their source, so neither refers to anything outside itself.
 * @see https://html.spec.whatwg.org/multipage/workers.html#dedicated-workers-and-the-worker-interface
 */

/** 👷️ One helper: instantiates the module once, stubbing every import, then answers each task; a failure answers empty. */
export function offloadWorker(scope: any): void {
  let instance: Promise<any> | undefined;
  scope.onmessage = async (event: any) => {
    const { module, task, input }: { module: WebAssembly.Module; task: string; input: Uint8Array } = event.data;
    let answer = new Uint8Array(0);
    try {
      instance ??= (async () => {
        const imports: Record<string, Record<string, () => never>> = {};
        for (const row of WebAssembly.Module.imports(module)) (imports[row.module] ??= {})[row.name] = () => { throw new Error(`offload.import ${row.name}`); };
        const exports = ((await WebAssembly.instantiate(module, imports)) as unknown as WebAssembly.Instance).exports as any;
        exports._initialize?.();
        return exports;
      })();
      const exports = await instance;
      const name = new TextEncoder().encode(task);
      const at = exports.offload_reserve(name.length + input.length) >>> 0;
      const view = new Uint8Array(exports.memory.buffer, at, name.length + input.length);
      view.set(name);
      view.set(input, name.length);
      const held = BigInt.asUintN(64, exports.offload_run(name.length));
      answer = new Uint8Array(exports.memory.buffer, Number(held >> 32n), Number(held & 0xffffffffn)).slice();
    } catch (error) {
      instance = undefined;
      console.warn(`[offload] ${error}`);
    }
    scope.postMessage(answer, [answer.buffer]);
  };
}

/** 🏊️ The helper pool of one actor. Without workers or a module it has no capacity; a helper whose answer nobody asks for
 * within `abandonMs` is terminated, which is how cancellation and the end of a run release every helper. */
export function createOffload(url: string, worker: (scope: any) => void, scope: any = globalThis, abandonMs = 10_000) {
  type Helper = { worker: any; ticket: bigint; used: number };
  const helpers: Helper[] = [];
  const answers = new Map<bigint, Uint8Array | undefined>();
  const asked = new Map<bigint, number>();
  let module: unknown;
  let loading = false;
  let failures = 0;
  let next = 0n;
  let script: string | undefined;
  let sweeper: unknown;
  const size = () => {
    const cores = scope.navigator?.hardwareConcurrency ?? 1;
    const memory = scope.navigator?.deviceMemory ?? 8;
    return Math.max(0, Math.min(cores - 2, memory >= 8 ? 4 : memory >= 4 ? 2 : 0));
  };
  const load = () => {
    loading = true;
    Promise.resolve(scope.fetch(url)).then(async (response: any) => {
      if (!response.ok) throw new Error(`${response.status}`);
      module = await scope.WebAssembly.compile(await response.arrayBuffer());
    }).catch((error: unknown) => { failures = Infinity; console.info(`[offload] unavailable: ${error}`); });
  };
  const retire = (helper: Helper) => {
    helper.worker.terminate();
    helpers.splice(helpers.indexOf(helper), 1);
    if (helpers.length === 0 && sweeper !== undefined) { scope.clearInterval(sweeper); sweeper = undefined; }
  };
  const settle = (helper: Helper, answer: Uint8Array) => {
    if (answers.has(helper.ticket)) answers.set(helper.ticket, answer);
    helper.ticket = 0n;
    helper.used = scope.Date.now();
  };
  const sweep = () => {
    const now = scope.Date.now();
    for (const helper of [...helpers]) {
      if (now - (helper.ticket === 0n ? helper.used : asked.get(helper.ticket) ?? 0) < abandonMs) continue;
      answers.delete(helper.ticket);
      asked.delete(helper.ticket);
      retire(helper);
    }
  };
  const spawn = (): Helper => {
    script ??= scope.URL.createObjectURL(new scope.Blob([`(${worker.toString()})(self);`], { type: "text/javascript" }));
    const helper: Helper = { worker: new scope.Worker(script), ticket: 0n, used: scope.Date.now() };
    helper.worker.onmessage = (event: any) => settle(helper, event.data);
    helper.worker.onerror = () => { failures += 1; settle(helper, new Uint8Array(0)); retire(helper); };
    helpers.push(helper);
    sweeper ??= scope.setInterval(sweep, abandonMs / 5);
    return helper;
  };
  return {
    capacity(): number {
      if (typeof scope.Worker !== "function" || failures > 1 || size() === 0) return 0;
      if (module === undefined) { if (!loading) load(); return 0; }
      return size();
    },
    submit(task: string, input: Uint8Array): bigint {
      if (module === undefined || failures > 1) return 0n;
      const idle = helpers.find(helper => helper.ticket === 0n);
      if (!idle && helpers.length >= size()) return 0n;
      try {
        const helper = idle ?? spawn();
        const owned = input.slice();
        const ticket = ++next;
        helper.ticket = ticket;
        answers.set(ticket, undefined);
        asked.set(ticket, scope.Date.now());
        helper.worker.postMessage({ module, task, input: owned }, [owned.buffer]);
        return ticket;
      } catch (error) {
        failures = Infinity;
        console.info(`[offload] unavailable: ${error}`);
        return 0n;
      }
    },
    poll(ticket: bigint): Uint8Array | undefined {
      if (!answers.has(ticket)) return new Uint8Array(0);
      const answer = answers.get(ticket);
      if (answer === undefined) { asked.set(ticket, scope.Date.now()); return undefined; }
      if (answer.length === 0) failures += 1;
      answers.delete(ticket);
      asked.delete(ticket);
      return answer;
    },
  };
}
