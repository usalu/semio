/** 👀️ Stream-primary folder watch: the coalesced poll, its suppression while the stream is open, one stream per folder and abort on close. */
import recoveryVectors from "./🧫️recovery.json";
import { encodeDocumentArchiveBytes } from "../../🟦️.ts";
import type { BackboneWorkerTestDependencies } from "../../🔨️modules/🏪️store/👷️worker/🟦️.ts";
import { workerLawFakesV1, WORKER_LAW_ACTOR_IDENTITY_GRANT } from "../🧰️worker-law-fakes/🟦️.ts";
import type { TestSource } from "../🧰️worker-law-fakes/🟦️.ts";

type ArtifactActorConfig = import("../../🟦️.ts").ArtifactActorConfig;
  type StreamMuxEndpointV1 = import("@semio-tech/framework/io/stream-mux").StreamMuxEndpointV1;
  type StreamMuxHandlersV1 = import("@semio-tech/framework/io/stream-mux").StreamMuxHandlersV1;
type Vitest = NonNullable<ImportMeta["vitest"]>;

export async function registerFolderWatchTests(vitest: Vitest, dependencies: BackboneWorkerTestDependencies, source: TestSource): Promise<void> {
  const { beforeEach, describe, expect, it, vi } = vitest;
  const { resetWorkerLaw } = workerLawFakesV1(vitest, dependencies, source);
  const { installStreamMuxEndpoint, openArtifact, artifactState, closeArtifact, SANITY_POLL_MIN_MS } = dependencies;
  //#region 🔖️OfflineResilienceTests
  describe("backbone-worker offline resilience", () => {

    beforeEach(resetWorkerLaw);

    /** 🔀️ The page's stream channel as the worker sees it: every open is a recorded stream whose handlers the test drives. */
    class FakeStreamEndpoint implements StreamMuxEndpointV1 {
      readonly streams: { readonly route: string; readonly key: string; readonly handlers: StreamMuxHandlersV1; closed: boolean }[] = [];
      open(route: string, key: string, handlers: StreamMuxHandlersV1, options: { readonly signal?: AbortSignal } = {}): { close(): void } {
        const stream = { route, key, handlers, closed: false };
        this.streams.push(stream);
        options.signal?.addEventListener("abort", () => (stream.closed = true), { once: true });
        return { close: () => (stream.closed = true) };
      }
    }

    function folderOnlyConfig(documentId: string): ArtifactActorConfig {
      return { documentId, schema: "demo/v1", bindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: `/tmp/${documentId}` }], actor: "actor-1", actorIdentityGrant: WORKER_LAW_ACTOR_IDENTITY_GRANT };
    }

    function notFoundResponse() {
      return { ok: false, status: 404, statusText: "not found", headers: { get: () => null }, json: async () => ({}), text: async () => "" };
    }

    async function flushMicrotasks(): Promise<void> {
      await new Promise((resolve) => setTimeout(resolve, 0));
      await new Promise((resolve) => setTimeout(resolve, 0));
    }

    it("poll never overlaps itself: concurrent revalidateFolder() calls collapse into one coalesced follow-up", async () => {
      installStreamMuxEndpoint(new FakeStreamEndpoint());
      let fetchCalls = 0;
      const gates: Array<() => void> = [];
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = async () => {
        fetchCalls += 1;
        await new Promise<void>((resolve) => gates.push(resolve));
        return notFoundResponse();
      };

      try {
        openArtifact(folderOnlyConfig("doc-overlap"));
        const state = artifactState("doc-overlap")!;
        await flushMicrotasks();
        expect(fetchCalls).toBe(1);

        const call2 = state.revalidateFolder();
        const call3 = state.revalidateFolder();
        const call4 = state.revalidateFolder();
        await flushMicrotasks();
        expect(fetchCalls).toBe(1);

        gates.shift()!();
        await flushMicrotasks();
        expect(fetchCalls).toBe(2);

        gates.shift()!();
        await Promise.all([call2, call3, call4]);
        expect(fetchCalls).toBe(2);
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        closeArtifact("doc-overlap");
        installStreamMuxEndpoint(null);
      }
    });

    it("poll is suppressed while the folder's change stream is open and resumes once it ends", async () => {
      const endpoint = new FakeStreamEndpoint();
      installStreamMuxEndpoint(endpoint);
      let fetchCalls = 0;
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = async () => {
        fetchCalls += 1;
        return notFoundResponse();
      };
      vi.useFakeTimers();
      const randomSpy = vi.spyOn(Math, "random").mockReturnValue(0);

      try {
        openArtifact(folderOnlyConfig("doc-sanity"));
        const state = artifactState("doc-sanity")!;
        await vi.advanceTimersByTimeAsync(0);
        expect(fetchCalls).toBe(1);

        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS + 1);
        expect(fetchCalls).toBe(2);

        const stream = endpoint.streams.at(-1)!;
        stream.handlers.opened?.("resumed");
        expect(state.watchHealthy).toBe(true);
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS + 1);
        expect(fetchCalls).toBe(2);

        stream.handlers.end?.("failed", "route-removed");
        expect(state.watchHealthy).toBe(false);
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS + 1);
        expect(fetchCalls).toBe(3);
      } finally {
        randomSpy.mockRestore();
        vi.useRealTimers();
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        closeArtifact("doc-sanity");
        installStreamMuxEndpoint(null);
      }
    });

    it("opens ONE backbone.folder stream per folder document: fresh opens and notices revalidate, closing cancels it", async () => {
      const endpoint = new FakeStreamEndpoint();
      installStreamMuxEndpoint(endpoint);
      let fetchCalls = 0;
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = async () => {
        fetchCalls += 1;
        return notFoundResponse();
      };
      try {
        openArtifact(folderOnlyConfig("doc-stream"));
        await flushMicrotasks();
        expect(endpoint.streams.map((stream) => stream.route)).toEqual(["backbone.folder"]);
        expect(endpoint.streams[0]!.key.startsWith("folder://")).toBe(true);
        expect(fetchCalls).toBe(1);
        const stream = endpoint.streams[0]!;
        stream.handlers.opened?.("resumed");
        await flushMicrotasks();
        expect(fetchCalls).toBe(1);
        stream.handlers.opened?.("fresh");
        await flushMicrotasks();
        expect(fetchCalls).toBe(2);
        await stream.handlers.data?.("changed");
        expect(fetchCalls).toBe(3);
        expect(stream.closed).toBe(false);
        closeArtifact("doc-stream");
        expect(stream.closed).toBe(true);
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        closeArtifact("doc-stream");
        installStreamMuxEndpoint(null);
      }
    });


    it("retries an unreadable folder with a healthy stream and clears it only on an authoritative absence", async () => {
      const endpoint = new FakeStreamEndpoint();
      installStreamMuxEndpoint(endpoint);
      const originalFetch = globalThis.fetch;
      const errors = vi.spyOn(console, "error").mockImplementation(() => {});
      vi.useFakeTimers();
      const randomSpy = vi.spyOn(Math, "random").mockReturnValue(0);
      let calls = 0;
      (globalThis as unknown as { fetch: unknown }).fetch = (_url: string, init?: RequestInit) => {
        calls += 1;
        if (calls === 1) return new Promise((_resolve, reject) => init?.signal?.addEventListener("abort", () => reject(init?.signal?.reason), { once: true }));
        return Promise.resolve(notFoundResponse());
      };
      try {
        openArtifact(folderOnlyConfig("doc-healthy-recovery"));
        const state = artifactState("doc-healthy-recovery")!;
        endpoint.streams[0]!.handlers.opened?.("resumed");
        await vi.advanceTimersByTimeAsync(15_001);
        expect(state.status.writeFailure?.code).toBe("folder-unreadable");
        expect(calls).toBe(1);
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS - 15_000);
        expect(calls).toBe(2);
        expect(state.status.writeFailure).toBeUndefined();
        expect(state.watchHealthy).toBe(true);
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS);
        expect(calls).toBe(2);
      } finally {
        closeArtifact("doc-healthy-recovery");
        randomSpy.mockRestore();
        vi.useRealTimers();
        errors.mockRestore();
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        installStreamMuxEndpoint(null);
      }
    });


    it("retries a healthy stream failure to a valid archive and closes without another poll", async () => {
      const endpoint = new FakeStreamEndpoint();
      installStreamMuxEndpoint(endpoint);
      const originalFetch = globalThis.fetch;
      const errors = vi.spyOn(console, "error").mockImplementation(() => {});
      vi.useFakeTimers();
      const randomSpy = vi.spyOn(Math, "random").mockReturnValue(0);
      const archive = encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode("recovered"), parent_spr: [], members: [] });
      let calls = 0;
      (globalThis as unknown as { fetch: unknown }).fetch = (_url: string, init?: RequestInit) => {
        calls += 1;
        if (calls === 1) return new Promise((_resolve, reject) => init?.signal?.addEventListener("abort", () => reject(init?.signal?.reason), { once: true }));
        return Promise.resolve({ ok: true, status: 200, headers: { get: () => null }, arrayBuffer: async () => archive.slice().buffer });
      };
      try {
        openArtifact(folderOnlyConfig("doc-healthy-archive"));
        const state = artifactState("doc-healthy-archive")!;
        endpoint.streams[0]!.handlers.opened?.("resumed");
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS + 1);
        expect(calls).toBe(2);
        expect(state.status.writeFailure).toBeUndefined();
        expect([...state.folderArchive!]).toEqual([...archive]);
        closeArtifact("doc-healthy-archive");
        await vi.advanceTimersByTimeAsync(SANITY_POLL_MIN_MS * 2);
        expect(calls).toBe(2);
      } finally {
        closeArtifact("doc-healthy-archive");
        randomSpy.mockRestore();
        vi.useRealTimers();
        errors.mockRestore();
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        installStreamMuxEndpoint(null);
      }
    });

    it("applies authoritative absence recovery vectors without clearing divergence or stale reads", async () => {
      const originalFetch = globalThis.fetch;
      installStreamMuxEndpoint(null);
      try {
        for (const vector of recoveryVectors) {
          const id = `doc-absence-${vector.status}-${vector.prior}`;
          (globalThis as unknown as { fetch: unknown }).fetch = async () => ({ ...notFoundResponse(), status: vector.status });
          openArtifact(folderOnlyConfig(id));
          const state = artifactState(id)!;
          await flushMicrotasks();
          state.status = { ...state.status, writeFailure: { code: vector.prior as "folder-unreadable" | "external-divergence" } };
          await state.revalidateFolder();
          expect(state.status.writeFailure?.code ?? null).toBe(vector.expected);
          closeArtifact(id);
        }
        let release!: () => void;
        (globalThis as unknown as { fetch: unknown }).fetch = async () => { await new Promise<void>((resolve) => { release = resolve; }); return notFoundResponse(); };
        openArtifact(folderOnlyConfig("doc-stale-absence"));
        const state = artifactState("doc-stale-absence")!;
        await flushMicrotasks();
        state.status = { ...state.status, writeFailure: { code: "folder-unreadable" } };
        state.folderArchive = new Uint8Array([1]);
        release();
        await flushMicrotasks();
        expect(state.status.writeFailure?.code).toBe("folder-unreadable");
        expect([...state.folderArchive!]).toEqual([1]);
        closeArtifact("doc-stale-absence");
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        installStreamMuxEndpoint(null);
      }
    });

    it("announces the first archive read while edits are already pending, and calls a later change under them a divergence", async () => {
      const originalFetch = globalThis.fetch;
      installStreamMuxEndpoint(null);
      let stored = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [1], members: [] });
      let release!: () => void;
      const gate = new Promise<void>((resolve) => { release = resolve; });
      (globalThis as unknown as { fetch: unknown }).fetch = async () => { await gate; return { ok: true, status: 200, headers: { get: () => null }, arrayBuffer: async () => stored.slice().buffer }; };
      try {
        openArtifact(folderOnlyConfig("doc-edited-before-read"));
        const state = artifactState("doc-edited-before-read")!;
        await flushMicrotasks();
        state.pendingMutations.push({} as (typeof state.pendingMutations)[number]);
        release();
        await flushMicrotasks();
        expect(state.status.writeFailure).toBeUndefined();
        expect([...state.folderArchive!]).toEqual([...stored]);
        stored = encodeDocumentArchiveBytes({ parent_pack: [2], parent_spr: [2], members: [] });
        await state.revalidateFolder();
        expect(state.status.writeFailure?.code).toBe("external-divergence");
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
        closeArtifact("doc-edited-before-read");
      }
    });

    it("abort on close cancels an in-flight folder fetch", async () => {
      let capturedSignal: AbortSignal | undefined;
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = (_url: string, init?: RequestInit) => {
        capturedSignal = init?.signal ?? undefined;
        return new Promise(() => {});
      };
      installStreamMuxEndpoint(null);

      try {
        openArtifact(folderOnlyConfig("doc-abort"));
        await Promise.resolve();
        expect(capturedSignal).toBeDefined();
        expect(capturedSignal?.aborted).toBe(false);

        closeArtifact("doc-abort");
        expect(capturedSignal?.aborted).toBe(true);
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

  });
  //#endregion 🔖️OfflineResilienceTests
}
