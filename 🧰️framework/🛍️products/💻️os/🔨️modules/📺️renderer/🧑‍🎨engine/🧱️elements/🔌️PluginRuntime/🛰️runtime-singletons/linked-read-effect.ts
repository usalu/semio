/** 🔗️ The browser host of a guest's `link-resolve` on a page without a hub: the shell registers where linked artifacts are
 * found, and every request is completed at most once, asynchronously, on the instance that raised it. */
import { GUEST_HOST_ANSWER_CEILING_BYTES } from "@semio-tech/framework";
import { encodeFaultPack } from "@semio-tech/framework/packs";
import type { Fault } from "../../../../../../../../🔨️modules/⚠️diagnostic/🧾️retained/🟦️.ts";
import { readLinkedArtifactJson } from "../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/📥️decode/🟦️.ts";
import type { ArtifactLink } from "../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/🟦️.ts";

export const LINKED_READ_MAXIMUM_PENDING = 4;
export const LINKED_READ_DEADLINE_MS = 120_000;
const LINK_MAXIMUM_BYTES = 16384;

/** 🗂️ Answers one link with the target's snapshot Pack, or throws an error whose message is a `link-read.*` code. */
export type LinkedArtifactSourceV1 = Readonly<{ read: (link: ArtifactLink, signal: AbortSignal) => Promise<Uint8Array> }>;
export type LinkedReadOutcome = Readonly<{ ok: Uint8Array }> | Readonly<{ fault: Uint8Array }>;

const sources: LinkedArtifactSourceV1[] = [];

/** 📇️ Lends the page's linked artifacts to every program handle until the returned release runs; the last one wins. */
export function registerLinkedArtifactSource(source: LinkedArtifactSourceV1): () => void {
  sources.push(source);
  return () => {
    const index = sources.lastIndexOf(source);
    if (index >= 0) sources.splice(index, 1);
  };
}

export const isLinkedReadEffect = (effect: { readonly tag?: string }): boolean => effect.tag === "link-resolve";

function refusal(message: string): LinkedReadOutcome {
  const fault = { origin: "framework", code: "artifact.link.resolve", severity: "error", message: message.slice(0, 256), scope: {}, retryable: false } satisfies Omit<Fault, "retainedProgress">;
  return { fault: encodeFaultPack(fault) };
}

/** 📬️ Settles one request against `source`; cancellation and the deadline win over a source that does not return. */
export async function answerLinkedRead(source: LinkedArtifactSourceV1 | undefined, wire: unknown, signal: AbortSignal): Promise<LinkedReadOutcome> {
  let abort = (): void => {};
  const aborted = new Promise<never>((_, reject) => {
    abort = () => reject(new Error("link-read.cancelled"));
    signal.addEventListener("abort", abort, { once: true });
  });
  const work = async (): Promise<Uint8Array> => {
    signal.throwIfAborted();
    const bytes = wire instanceof Uint8Array ? wire : Array.isArray(wire) ? Uint8Array.from(wire as number[]) : undefined;
    if (!bytes) throw new Error("link-read.invalid-link");
    if (bytes.byteLength > LINK_MAXIMUM_BYTES) throw new Error("link-read.link-capacity");
    const link = await readLinkedArtifactJson(bytes, signal);
    if (!source) throw new Error("link-read.target-unavailable");
    const answer = await source.read(link, signal);
    if (answer.byteLength > GUEST_HOST_ANSWER_CEILING_BYTES) throw new Error("link-read.capacity");
    return answer;
  };
  try {
    return { ok: await Promise.race([work(), aborted]) };
  } catch (error) {
    return refusal(error instanceof Error ? error.message : "link-read.failed");
  } finally {
    signal.removeEventListener("abort", abort);
  }
}

/** 🚪️ What a program handle lends the server: its completion door and where the answers' consequences go. */
export type LinkedReadPort<Response> = Readonly<{
  capture: (instanceId: number, req: bigint) => Readonly<{ complete: (outcome: LinkedReadOutcome) => Promise<Response> }>;
  publish: (instanceId: number, response: Response) => void;
  report: (instanceId: number, error: unknown) => void;
  deadlineMs?: number;
}>;

/** 📮️ Retains each request id of each instance until one completion or the instance closes, at most four at a time. */
export function createLinkedReadServer<Response>(port: LinkedReadPort<Response>) {
  const instances = new Map<number, { readonly seen: Set<bigint>; readonly pending: Set<AbortController> }>();
  return {
    serve(instanceId: number, effect: { readonly val?: unknown }): void {
      const { req, link } = (effect.val ?? {}) as { readonly req?: unknown; readonly link?: unknown };
      if (typeof req !== "bigint") return port.report(instanceId, new Error("link-read.invalid-request"));
      const owner = instances.get(instanceId) ?? { seen: new Set<bigint>(), pending: new Set<AbortController>() };
      instances.set(instanceId, owner);
      if (owner.seen.has(req)) return;
      owner.seen.add(req);
      const retired = (): boolean => instances.get(instanceId) !== owner;
      const report = (error: unknown): void => { if (!retired()) port.report(instanceId, error); };
      let completion: ReturnType<LinkedReadPort<Response>["capture"]>;
      try { completion = port.capture(instanceId, req); }
      catch (error) { return report(error); }
      const full = owner.pending.size >= LINKED_READ_MAXIMUM_PENDING;
      const controller = new AbortController();
      if (!full) owner.pending.add(controller);
      const deadline = setTimeout(() => controller.abort(), port.deadlineMs ?? LINKED_READ_DEADLINE_MS);
      const answer = full ? Promise.resolve(refusal("link-read.capacity")) : new Promise((resolve) => setTimeout(resolve, 0)).then(() => answerLinkedRead(sources.at(-1), link, controller.signal));
      void answer
        .then(async (outcome) => {
          if (retired()) return;
          const response = await completion.complete(outcome);
          if (!retired()) port.publish(instanceId, response);
        })
        .catch(report)
        .finally(() => {
          clearTimeout(deadline);
          owner.pending.delete(controller);
        });
    },
    retire(instanceId: number): void {
      const owner = instances.get(instanceId);
      instances.delete(instanceId);
      for (const controller of owner?.pending ?? []) controller.abort();
    },
  };
}
