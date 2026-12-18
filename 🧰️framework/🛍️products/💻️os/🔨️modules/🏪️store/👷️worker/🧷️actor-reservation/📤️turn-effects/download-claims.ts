/** 🎟️ Retains only download handles published by the current document actor. */
import { browserActorActionOwnerMatchesV1, type BrowserActorActionOwnerV1, type BrowserActorClaimedDownloadOfferV1, type BrowserActorActionResultV1, type BrowserActorMountedDownloadRequestV1, type BrowserActorOperationStartV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { parseClaimedDownloadMetadata } from "@semio-tech/framework-actor/wire-turn";

type Descriptor = ReturnType<typeof parseClaimedDownloadMetadata>;
type Claim = { child: object; descriptor: Descriptor; closed: boolean };
type Birth = { child: object; owner: BrowserActorActionOwnerV1; started: BrowserActorOperationStartV1; posted: boolean; pending?: Descriptor };
const sameDescriptor = (left: Descriptor, right: Descriptor) => left.filename === right.filename && left.mimeType === right.mimeType && left.data === right.data && left.encoding === right.encoding && left.maximumBytes === right.maximumBytes;
const sourceKey = (operation: string, generation: string) => `${operation}:${generation}`;

export class ClaimedDownloadRegistry {
  private readonly claims = new Map<string, Claim>();
  private readonly births = new Map<string, Birth>();

  started(child: object, action: BrowserActorActionOwnerV1, started: BrowserActorOperationStartV1): void {
    if (started.operationId === "0") return;
    const key = sourceKey(started.operationId, started.generation);
    const previous = this.births.get(key);
    if (previous !== undefined) {
      if (previous.child !== child || !browserActorActionOwnerMatchesV1(previous.owner, action)) throw new Error("claimed-download-conflicting-operation");
      return;
    }
    const { scope, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence } = action;
    if (this.births.size >= 64) this.births.delete(this.births.keys().next().value!);
    this.births.set(key, { child, owner: { scope: { ...scope }, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence }, started, posted: false });
  }

  late(child: object, operation: bigint, generation: bigint, descriptor: Descriptor): BrowserActorClaimedDownloadOfferV1 | undefined {
    const birth = this.births.get(sourceKey(operation.toString(), generation.toString()));
    if (birth === undefined || birth.child !== child) throw new Error("claimed-download-foreign-operation");
    if (birth.posted) return this.offer(birth, descriptor);
    if (birth.pending !== undefined && !sameDescriptor(birth.pending, descriptor)) throw new Error("claimed-download-conflicting-publication");
    birth.pending = descriptor;
  }

  markPosted(child: object, result: BrowserActorActionResultV1): BrowserActorClaimedDownloadOfferV1 | undefined {
    if (result.outcome !== "guest-applied") {
      for (const [key, birth] of this.births) {
        if (birth.child === child && !birth.posted && browserActorActionOwnerMatchesV1(birth.owner, result)) this.births.delete(key);
      }
      return;
    }
    if (result.started === undefined) return;
    const birth = this.births.get(sourceKey(result.started.operationId, result.started.generation));
    if (birth === undefined || birth.child !== child || birth.posted || !browserActorActionOwnerMatchesV1(birth.owner, result)) return;
    const pending = birth.pending;
    birth.posted = true;
    delete birth.pending;
    if (pending !== undefined) return this.offer(birth, pending);
  }

  private offer(birth: Birth, descriptor: Descriptor): BrowserActorClaimedDownloadOfferV1 | undefined {
    const { started, child, owner } = birth;
    if (!this.publish(child, BigInt(started.operationId), BigInt(started.generation), descriptor)) return;
    return { kind: "browser-actor-claimed-download-offer", ...owner, started, filename: descriptor.filename, mimeType: descriptor.mimeType, maximumBytes: descriptor.maximumBytes };
  }

  publish(child: object, operation: bigint, generation: bigint, descriptor: Descriptor): boolean {
    const key = sourceKey(operation.toString(), generation.toString()), previous = this.claims.get(key);
    if (previous !== undefined) {
      if (previous.child !== child || !sameDescriptor(previous.descriptor, descriptor)) throw new Error("claimed-download-conflicting-publication");
      return false;
    }
    if (this.claims.size >= 32) {
      const closed = [...this.claims].find(([, claim]) => claim.closed);
      if (closed === undefined) throw new Error("claimed-download-capacity");
      this.claims.delete(closed[0]);
    }
    this.claims.set(key, { child, descriptor, closed: false });
    return true;
  }

  require(child: object, input: BrowserActorMountedDownloadRequestV1): void {
    const claim = this.claims.get(sourceKey(input.operationId, input.generation));
    if (claim === undefined || claim.child !== child || claim.closed) throw new Error("claimed-download-foreign-source");
    if (BigInt(input.offset) + BigInt(input.length) > BigInt(claim.descriptor.maximumBytes)) throw new Error("claimed-download-bound");
  }

  settle(child: object, input: BrowserActorMountedDownloadRequestV1): void {
    this.require(child, input);
    this.claims.get(sourceKey(input.operationId, input.generation))!.closed = true;
  }

  close(): void { this.claims.clear(); this.births.clear(); }
}
