import { expect, test } from "bun:test";
import { createOffload, offloadWorker } from "../🟦️.ts";

function host(cores: number, ok = true) {
  const state = { now: 0, sweep: () => {}, workers: [] as any[] };
  const scope = {
    navigator: { hardwareConcurrency: cores, deviceMemory: 8 },
    fetch: async () => ({ ok, status: ok ? 200 : 404, arrayBuffer: async () => new ArrayBuffer(0) }),
    WebAssembly: { compile: async () => ({}) },
    URL: { createObjectURL: () => "blob:offload" },
    Blob,
    Date: { now: () => state.now },
    setInterval: (sweep: () => void) => { state.sweep = sweep; return 1; },
    clearInterval: () => { state.sweep = () => {}; },
    Worker: class { terminated = false; onmessage?: (event: any) => void; onerror?: () => void; constructor() { state.workers.push(this); } postMessage() {} terminate() { this.terminated = true; } },
  };
  return { state, pool: createOffload("offload.wasm", offloadWorker, scope, 1000) };
}
const ready = async (pool: ReturnType<typeof createOffload>) => { pool.capacity(); await new Promise(resolve => setTimeout(resolve, 0)); return pool.capacity(); };

test("answers arrive once and failures are empty", async () => {
  const { state, pool } = host(12);
  expect(await ready(pool)).toBe(4);
  const tickets = [1, 2, 3, 4].map(() => pool.submit("depth-map", new Uint8Array([1])));
  expect(tickets).toEqual([1n, 2n, 3n, 4n]);
  expect(pool.submit("depth-map", new Uint8Array([1]))).toBe(0n);
  expect(pool.poll(1n)).toBeUndefined();
  state.workers[0].onmessage({ data: new Uint8Array([7]) });
  expect(pool.poll(1n)).toEqual(new Uint8Array([7]));
  expect(pool.poll(1n)).toEqual(new Uint8Array(0));
  state.workers[1].onerror();
  expect(pool.poll(2n)).toEqual(new Uint8Array(0));
});

test("a helper nobody asks for is terminated", async () => {
  const { state, pool } = host(4);
  expect(await ready(pool)).toBe(2);
  pool.submit("depth-map", new Uint8Array([1]));
  state.now = 999;
  state.sweep();
  expect(state.workers[0].terminated).toBe(false);
  state.now = 2000;
  state.sweep();
  expect(state.workers[0].terminated).toBe(true);
});

test("without a module or spare cores there is no capacity", async () => {
  expect(await ready(host(2).pool)).toBe(0);
  expect(await ready(host(12, false).pool)).toBe(0);
});
