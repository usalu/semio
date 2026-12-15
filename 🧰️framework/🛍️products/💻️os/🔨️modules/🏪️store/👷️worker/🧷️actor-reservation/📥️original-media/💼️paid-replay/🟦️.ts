import type { OriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { OriginalOperationSource, type OriginalOperationAdmission, type OriginalOperationReceipt } from "@semio-tech/framework-actor/retained-turn";
import schema from "../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🔣️reply.schema.json" with { type: "json" };
import retryPolicy from "../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🔣️retry-policy.json" with { type: "json" };

type Result = Readonly<{ mutationCount: number; hostEffects: readonly (readonly number[])[]; historyPatches: readonly (readonly number[])[] }>;
const maxEffects = schema.properties.hostEffects.maxItems;
const maxHistories = schema.properties.historyPatches.maxItems;
const headerBytes = 12 + 4 * (maxEffects + maxHistories);
const maxBytes = headerBytes + maxEffects * schema.properties.hostEffects.items.maxItems + maxHistories * schema.properties.historyPatches.items.maxItems;
const clock = () => BigInt(Math.floor(performance.now() * 1000));
const fundedSlots = new Set<PaidTerminalReplay>();

/** 💼️ One funded terminal result, tied to the exact child and request until applied. */
export class PaidTerminalReplay {
  private held: { id: string; child: object; admission: OriginalOperationAdmission; source: OriginalOperationSource; bytes: Uint8Array | null; state: "reserved" | "writing" | "ready" | "reading" | "settling" } | null = null;
  private settled: { id: string; child: object } | null = null;
  private reserving = false;
  private readonly stock: OriginalBootstrapOwner;private readonly current: () => boolean;
  constructor(stock: OriginalBootstrapOwner, current: () => boolean) {this.stock=stock;this.current=current;}
  async reserve(id: string, child: object): Promise<void> {
    if (!id || !this.current() || this.held || this.reserving || id === this.settled?.id) throw Error("original-replay.owner-unavailable");
    this.reserving = true;
    try {
      const admission = await this.stock.admit();
      const source = new OriginalOperationSource(admission, clock);
      const g = admission.grant;
      if (!this.current() || g.maximumItems < retryPolicy.attempts || g.maximumDepth < 1 || g.maximumCapacityBytes < maxBytes || g.maximumReleaseBytes < maxBytes || g.maximumCopyBytes < retryPolicy.attempts * maxBytes || admission.fuel < retryPolicy.attempts + 1) {
        source.close(); await this.stock.returnClosed(admission, true); throw Error("original-replay.stock-refused");
      }
      this.held = { id, child, admission, source, bytes: null, state: "reserved" };
      fundedSlots.add(this);
    } finally { this.reserving = false; }
  }
  get unsettled(): boolean { return this.held !== null || this.reserving; }
  async releaseUnused(id: string, child: object): Promise<void> {
    const held = this.held;
    if (!held || held.id !== id || held.child !== child || held.bytes) throw Error("original-replay.not-unused");
    held.source.close();
    await this.stock.returnClosed(held.admission, true);
    this.held = null; fundedSlots.delete(this);
  }
  status(id: string, child: object): "empty" | "pending" | "ready" | "settled" {
    if (this.settled && !this.held) {
      if (this.settled.id === id && this.settled.child === child && this.current()) return "settled";
      throw Error("original-replay.owner-mismatch");
    }
    const held = this.held;
    if (!held) return "empty";
    if (held.id !== id || held.child !== child || !this.current()) throw Error("original-replay.owner-mismatch");
    return held.state === "ready" ? "ready" : "pending";
  }
  private require(id: string, child: object) {
    const held = this.held;
    if (!held || held.id !== id || held.child !== child || !this.current()) throw Error("original-replay.owner-mismatch");
    return held;
  }
  private async charge(held: NonNullable<PaidTerminalReplay["held"]>, spent: OriginalOperationReceipt["spent"]): Promise<void> {
    const turn = held.source.issue();
    const receipt: OriginalOperationReceipt = { input: turn.input, spent, workUnitsSpent: 1 };
    held.source.receive(receipt);
    await this.stock.receive(held.admission, receipt);
  }
  async commit(id: string, child: object, result: Result): Promise<void> {
    const held = this.require(id, child);
    if (held.state !== "reserved" || held.bytes || !Number.isInteger(result.mutationCount) || result.mutationCount < 0 || result.mutationCount > schema.properties.mutationCount.maximum || result.hostEffects.length > maxEffects || result.historyPatches.length > maxHistories) throw Error("original-replay.invalid-result");
    const pages = [...result.hostEffects, ...result.historyPatches];
    let size = headerBytes;
    for (const [index, page] of pages.entries()) {
      const limit = index < result.hostEffects.length ? schema.properties.hostEffects.items.maxItems : schema.properties.historyPatches.items.maxItems;
      if (!Array.isArray(page) || !page.length || page.length > limit || page.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw Error("original-replay.invalid-result");
      size += page.length;
    }
    if (size > maxBytes) throw Error("original-replay.invalid-result");
    const bytes = new Uint8Array(size), view = new DataView(bytes.buffer);
    view.setUint32(0, result.mutationCount, true); view.setUint32(4, result.hostEffects.length, true); view.setUint32(8, result.historyPatches.length, true);
    let offset = headerBytes;
    pages.forEach((page, index) => { view.setUint32(12 + index * 4, page.length, true); bytes.set(page, offset); offset += page.length; });
    held.bytes = bytes; held.state = "writing";
    await this.charge(held, { copiedItems: 1, copiedBytes: size, retainedCapacityBytes: size, releasedBytes: 0 });
    this.require(id, child); held.state = "ready";
  }
  async read(id: string, child: object): Promise<Result> {
    const held = this.require(id, child), bytes = held.bytes;
    if (!bytes || held.state !== "ready") throw Error("original-replay.not-ready");
    const remaining = held.source.retainedRemaining;
    if (remaining.maximumItems < 1 || remaining.maximumCopyBytes < bytes.length || held.source.fuelRemaining < 1) throw Error("original-replay.stock-refused");
    held.state = "reading";
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), effects = view.getUint32(4, true), histories = view.getUint32(8, true);
    let offset = headerBytes; const pages: number[][] = [];
    for (let index = 0; index < effects + histories; index++) { const length = view.getUint32(12 + index * 4, true); pages.push(Array.from(bytes.subarray(offset, offset + length))); offset += length; }
    await this.charge(held, { copiedItems: 1, copiedBytes: bytes.length, retainedCapacityBytes: 0, releasedBytes: 0 });
    this.require(id, child); held.state = "ready";
    return { mutationCount: view.getUint32(0, true), hostEffects: pages.slice(0, effects), historyPatches: pages.slice(effects) };
  }
  async settle(id: string, child: object): Promise<void> {
    const held = this.require(id, child), bytes = held.bytes;
    if (!bytes || held.state !== "ready") throw Error("original-replay.not-ready");
    if (held.source.retainedRemaining.maximumReleaseBytes < bytes.length || held.source.fuelRemaining < 1) throw Error("original-replay.stock-refused");
    held.state = "settling"; bytes.fill(0);
    await this.charge(held, { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: bytes.length });
    held.source.close(); await this.stock.returnClosed(held.admission, true);
    this.settled = { id, child }; this.held = null; fundedSlots.delete(this);
  }
}
