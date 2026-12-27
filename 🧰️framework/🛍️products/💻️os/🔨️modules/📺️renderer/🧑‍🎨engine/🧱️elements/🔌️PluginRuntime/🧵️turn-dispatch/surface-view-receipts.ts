import { decodeActorSurfaceViewReceipt } from "@semio-tech/framework/actor/wire-turn";
import type { ActorInstanceLifetime } from "@semio-tech/framework/actor/lifetime";
import type { WireTurnResult } from "../🪝️wire-codec/🟦️.ts";

const observersByActor = new Map<string, Set<(receipt: Uint8Array) => void>>();

/** 👀️ Hands every surface view receipt of this actor to `observer` until the returned release is called. */
export function observeActorSurfaceViews(actorId: string, observer: (receipt: Uint8Array) => void): () => void {
  const observers = observersByActor.get(actorId) ?? new Set<(receipt: Uint8Array) => void>();
  observers.add(observer);
  observersByActor.set(actorId, observers);
  return () => {
    observers.delete(observer);
    if (!observers.size && observersByActor.get(actorId) === observers) observersByActor.delete(actorId);
  };
}

/** 📨️ Delivers a turn's surface view receipt at the actor crossing, before the turn is returned. */
export function deliverActorSurfaceViewTurn(actorId: string, turn: WireTurnResult): WireTurnResult {
  if (turn.surfaceViewReceipt) for (const observer of observersByActor.get(actorId) ?? []) observer(turn.surfaceViewReceipt);
  return turn;
}

type Entry = { sequence: bigint; focusedWindowId: string | null; focusGeneration: number | undefined; bytes: Uint8Array | null };
export type SurfaceViewNotification = Readonly<{ kind: "requested" | "completed"; lifetime: ActorInstanceLifetime; surface: string; focusedWindowId: string | null; focusGeneration: number | undefined; viewSequence: bigint; receipt?: Uint8Array }>;

/** 📬️ Retains the exact receipt for each currently requested surface of one actor lifetime. */
export class SurfaceViewReceipts {
  private readonly lifetime: () => ActorInstanceLifetime | null;
  private readonly capacity: number;
  private readonly entries = new Map<string, Entry>();
  private readonly listeners = new Set<(event: SurfaceViewNotification) => void>();
  private disposed = false;

  constructor(lifetime: () => ActorInstanceLifetime | null, capacity = 256) {
    this.lifetime = lifetime;
    this.capacity = capacity;
  }

  expect(surface: string, sequence: bigint, focusedWindowId: string | null, focusGeneration?: number): void {
    this.expectMany([{ surface, sequence, focusedWindowId, focusGeneration }]);
  }

  expectMany(requests: readonly Readonly<{ surface: string; sequence: bigint; focusedWindowId: string | null; focusGeneration?: number }>[]): void {
    if (this.disposed) throw new Error("actor-surface-view.retired");
    const staged = new Map<string, Entry>();
    for (const { surface, sequence, focusedWindowId, focusGeneration } of requests) {
      if (typeof sequence !== "bigint" || sequence < 0n || sequence > 0xffffffffffffffffn) throw new Error("actor-surface-view.sequence");
      if (focusGeneration !== undefined && (!Number.isSafeInteger(focusGeneration) || focusGeneration < 0)) throw new Error("actor-surface-view.focus-generation");
      const previous = staged.get(surface) ?? this.entries.get(surface);
      if (previous && sequence <= previous.sequence) throw new Error("actor-surface-view.sequence");
      staged.set(surface, { sequence, focusedWindowId, focusGeneration, bytes: null });
    }
    let added = 0;
    for (const surface of staged.keys()) if (!this.entries.has(surface)) added += 1;
    if (this.entries.size + added > this.capacity) throw new Error("actor-surface-view.capacity");
    for (const [surface, entry] of staged) this.entries.set(surface, entry);
    const lifetime = this.lifetime();
    if (lifetime) for (const [surface, entry] of staged) this.notify({ kind: "requested", lifetime: { ...lifetime }, surface, focusedWindowId: entry.focusedWindowId, focusGeneration: entry.focusGeneration, viewSequence: entry.sequence });
  }

  receive(bytes: Uint8Array): void {
    if (this.disposed) return;
    const receipt = decodeActorSurfaceViewReceipt(bytes);
    const lifetime = this.lifetime();
    if (!lifetime || receipt.lifetime.activationGeneration !== lifetime.activationGeneration || receipt.lifetime.instanceId !== lifetime.instanceId || receipt.lifetime.guestLifetime !== lifetime.guestLifetime) return;
    const entry = this.entries.get(receipt.surface);
    if (entry && entry.sequence === receipt.viewSequence) {
      entry.bytes = bytes;
      this.notify({ kind: "completed", lifetime: { ...lifetime }, surface: receipt.surface, focusedWindowId: entry.focusedWindowId, focusGeneration: entry.focusGeneration, viewSequence: receipt.viewSequence, receipt: bytes });
    }
  }

  current(surface: string, sequence: bigint): Uint8Array | null {
    const entry = this.entries.get(surface);
    return entry?.sequence === sequence ? entry.bytes : null;
  }

  subscribe(listener: (event: SurfaceViewNotification) => void): () => void {
    if (this.disposed) return () => {};
    this.listeners.add(listener);
    const lifetime = this.lifetime();
    if (lifetime) for (const [surface, entry] of this.entries) {
      const request: SurfaceViewNotification = { kind: "requested", lifetime: { ...lifetime }, surface, focusedWindowId: entry.focusedWindowId, focusGeneration: entry.focusGeneration, viewSequence: entry.sequence };
      this.deliver(listener, request);
      if (entry.bytes) this.deliver(listener, { ...request, kind: "completed", receipt: entry.bytes });
    }
    return () => this.listeners.delete(listener);
  }

  private deliver(listener: (event: SurfaceViewNotification) => void, event: SurfaceViewNotification): void {
    try { listener(event); } catch (error) { globalThis.reportError?.(error); }
  }
  private notify(event: SurfaceViewNotification): void {
    for (const listener of this.listeners) this.deliver(listener, event);
  }

  clear(): void { this.disposed = true; this.entries.clear(); this.listeners.clear(); }
}

/** 🎯️ Reserves only panel surfaces from a batch before the actor receives it. */
export function reservePanelSurfaceViews<T extends { readonly kind: string; readonly payload: unknown }>(owner: SurfaceViewReceipts, events: readonly T[], panelSurfaces: ReadonlySet<string>, surfaceId: (event: T) => string, focusedWindowId: string | null, focusGeneration?: number): void {
  owner.expectMany(events.filter(event => event.kind === "surface-visible" && panelSurfaces.has(surfaceId(event))).map(event => ({ surface: surfaceId(event), sequence: (event.payload as { readonly viewSequence: bigint }).viewSequence, focusedWindowId, focusGeneration })));
}
