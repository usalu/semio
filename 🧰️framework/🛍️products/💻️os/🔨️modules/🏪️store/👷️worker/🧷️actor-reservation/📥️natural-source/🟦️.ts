/** 📚️ Crosses one natural source step into the verified actor under its existing write grant; the guest's mutations leave by the actor's ordinary backbone, where the hub decides. */
import type { BrowserActorNaturalSourceReceiptV1, BrowserActorNaturalSourceStepV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShardCommandIngressPage } from "@semio-tech/framework-actor/shard-client";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";

export type NaturalSourceActorPortsV1 = Readonly<{
  writable: () => boolean;
  invokeEvents: (events: BrowserActorChildValue[]) => Promise<BrowserActorChildValue>;
  invokePages: (page: ShardCommandIngressPage) => Promise<BrowserActorChildValue>;
}>;

const cancels = (step: BrowserActorNaturalSourceStepV1): boolean => (step.events[0]?.payload as { control?: string } | null | undefined)?.control === "cancel";

/** ⏳️ Only the first step waits for a document that is catching up; a started file keeps crossing through a short link loss. */
export const naturalSourceStepOpensV1 = (step: BrowserActorNaturalSourceStepV1): boolean => step.events[0]?.kind === "natural-source-prepare";

/** 🚫️ Refused before anything reaches the guest; a cancel is always let through so the guest releases the file. */
export function admitNaturalSourceStepV1(step: BrowserActorNaturalSourceStepV1, writable: boolean): void {
  if (!writable && !cancels(step)) throw new Error("action-read-only");
}

export async function crossActorNaturalSourceV1(step: BrowserActorNaturalSourceStepV1, ports: NaturalSourceActorPortsV1): Promise<BrowserActorChildValue> {
  admitNaturalSourceStepV1(step, ports.writable());
  const [head, ...following] = step.pages;
  return head
    ? await ports.invokePages({ ...head, following })
    : await ports.invokeEvents(step.events.map(({ kind, payload }) => (payload === null ? { tag: kind } : { tag: kind, val: payload as BrowserActorChildValue })) as unknown as BrowserActorChildValue[]);
}

const present = (value: unknown): unknown =>
  value && typeof value === "object" && "tag" in value ? ((value as { tag: unknown }).tag === "some" ? (value as { val?: unknown }).val : undefined) : value;

/** 🧾️ The receipt of one turn as the driver reads it; a turn that only reports another ingress state carries none. */
export function naturalSourceReceiptV1(commandIngress: unknown, backpressured: boolean): BrowserActorNaturalSourceReceiptV1 {
  const ack = present((commandIngress as { naturalSourceAck?: unknown } | null | undefined)?.naturalSourceAck);
  if (ack !== undefined && ack !== null) return { ingress: { tag: "natural-source-ack", val: ack } };
  return backpressured ? { ingress: { tag: "backpressure" } } : {};
}
