import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { backboneFolderHop, createWgpuPageHostIo } from "@semio-tech/framework-renderer-wgpu/host-io";

/** 🗃️ The PAGE half of the browser wgpu shell's folder door, over the language-neutral corpus
 * `🧫️fixtures/🧫️wgpu-backbone-folder-door` that the Rust half (`🐚️Shell/🧪️tests/🧪️wgpu-local-folders`) reads too: every
 * request the shell sends becomes exactly the corpus's one fetch against the dev host's backbone route, and every HTTP
 * outcome is answered exactly as the corpus says — the stored archive as base64, nothing-written-yet, a status, or the
 * transport refusal. */
type DoorRequest = { readonly name: string; readonly json: Record<string, string>; readonly fetch: { readonly method: string; readonly url: string; readonly body: boolean } };
type DoorAnswer = { readonly name: string; readonly verb: "read" | "write"; readonly response: { readonly status?: number; readonly body?: string; readonly error?: string }; readonly page: Record<string, unknown> };

const engine = join(dirname(fileURLToPath(import.meta.url)), "../..");
const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));
const corpus = readJson(join(engine, "🧪️tests/🧫️fixtures", "🧫️wgpu-backbone-folder-door", "🔣️.json")) as { readonly requests: readonly DoorRequest[]; readonly answers: readonly DoorAnswer[] };
const cancellation = readJson(join(engine, "🧪️tests/🧫️fixtures", "🧫️wgpu-backbone-folder-door", "cancellation.json")) as { readonly cases: readonly { readonly phase: string; readonly reason: string; readonly fetches: number }[] };
const archive = new Uint8Array([1, 2, 3]);

const base64Bytes = (value: string): Uint8Array => Uint8Array.from(atob(value), (character) => character.charCodeAt(0));

describe("wgpu backbone folder door", () => {

  it("turns every request of the corpus into exactly its one fetch on the backbone route", async () => {
    for (const request of corpus.requests) {
      const calls: { readonly url: string; readonly method: string | undefined; readonly body: unknown }[] = [];
      const fetchImpl = (async (url: string, init?: RequestInit) => {
        calls.push({ url, method: init?.method, body: init?.body });
        return new Response(null, { status: 204 });
      }) as unknown as typeof fetch;
      await backboneFolderHop(request.json as never, request.fetch.body ? archive : null, fetchImpl);
      expect(calls.map((call) => ({ url: call.url, method: call.method })), request.name).toEqual([{ url: request.fetch.url, method: request.fetch.method }]);
      if (request.fetch.body) expect(new Uint8Array(calls[0]!.body as ArrayBuffer), request.name).toEqual(archive);
      else expect(calls[0]!.body, request.name).toBeUndefined();
    }
  });

  it("answers every HTTP outcome of the corpus exactly as the corpus says", async () => {
    for (const answer of corpus.answers) {
      const fetchImpl = (async () => {
        if (answer.response.error !== undefined) throw new TypeError(answer.response.error);
        return new Response(answer.response.body === undefined ? null : (base64Bytes(answer.response.body).slice().buffer as ArrayBuffer), { status: answer.response.status });
      }) as unknown as typeof fetch;
      const request = { op: "backbone-folder", verb: answer.verb, uri: "folder:///Users/ada/drawings", documentId: "board.ports.directed.v1", ...(answer.verb === "write" ? { schema: "s.puzzle.2d" } : {}) } as const;
      expect(await backboneFolderHop(request, answer.verb === "write" ? archive : null, fetchImpl), answer.name).toEqual(answer.page);
    }
  });

  it("refuses a write that carries no archive without fetching, and is reachable through the page door", async () => {
    let fetched = false;
    const fetchImpl = (async () => {
      fetched = true;
      return new Response(null, { status: 200 });
    }) as unknown as typeof fetch;
    expect(await backboneFolderHop({ op: "backbone-folder", verb: "write", uri: "folder:///x", documentId: "d" }, null, fetchImpl)).toEqual({ error: "backbone-folder: a write carries no archive" });
    expect(fetched).toBe(false);
    const door = createWgpuPageHostIo();
    const answer = JSON.parse(await door(JSON.stringify({ op: "backbone-folder", verb: "write", uri: "folder:///x", documentId: "d" }), null)) as { readonly error?: string };
    expect(answer.error).toBe("backbone-folder: a write carries no archive");
  });

  it("cancels the live folder fetch when the requesting worker retires the read", async () => {
    const controller = new AbortController();
    const vector = cancellation.cases.find((entry) => entry.phase === "during")!;
    const reason = new Error(vector.reason);
    let fetchSignal: AbortSignal | undefined;
    let finishFetch: (() => void) | undefined;
    const fetchImpl = vi.fn((_url: string, init?: RequestInit) => new Promise<Response>((resolve, reject) => {
      fetchSignal = init?.signal ?? undefined;
      fetchSignal?.addEventListener("abort", () => reject(fetchSignal?.reason), { once: true });
      finishFetch = () => resolve(new Response(null, { status: 204 }));
    }));
    vi.stubGlobal("fetch", fetchImpl);
    try {
      const row = corpus.requests.find((request) => request.fetch.method === "GET")!;
      const pending = createWgpuPageHostIo()(JSON.stringify(row.json), null, controller.signal);
      expect(fetchImpl).toHaveBeenCalledTimes(vector.fetches);
      controller.abort(reason);
      finishFetch?.();
      expect(JSON.parse(await pending)).toEqual({ error: reason.message });
      expect(fetchSignal?.aborted).toBe(true);
    } finally {
      vi.unstubAllGlobals();
    }
  });
  it("refuses an already retired folder read without starting a fetch", async () => {
    const controller = new AbortController();
    const vector = cancellation.cases.find((entry) => entry.phase === "before")!;
    controller.abort(new Error(vector.reason));
    const fetchImpl = vi.fn();
    vi.stubGlobal("fetch", fetchImpl);
    try {
      const row = corpus.requests.find((request) => request.fetch.method === "GET")!;
      expect(JSON.parse(await createWgpuPageHostIo()(JSON.stringify(row.json), null, controller.signal))).toEqual({ error: vector.reason });
      expect(fetchImpl).toHaveBeenCalledTimes(vector.fetches);
    } finally {
      vi.unstubAllGlobals();
    }
  });

});
