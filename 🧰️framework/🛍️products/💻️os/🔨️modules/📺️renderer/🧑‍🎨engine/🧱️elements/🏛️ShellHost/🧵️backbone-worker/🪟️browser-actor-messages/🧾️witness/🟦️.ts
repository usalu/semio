import { acceptWitnessOfferV1, type WitnessAnswerV1, type WitnessOfferV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";

type LiveWitnessOwner = { clientInstanceId: string; activationGeneration: string; verifiedSurfaceId: string; sessionInstanceId: number; actions: BrowserActorActionMailboxV1 };
type LiveSession = { clientInstanceId: string; session: { instanceId: number } };

/** 📥️ Routes a worker offer only to the current document session and actor mailbox. */
export async function routeWitnessOfferV1(offer: WitnessOfferV1, current: () => { entry: LiveSession | undefined; retained: LiveWitnessOwner | undefined }, answer: (value: WitnessAnswerV1) => void): Promise<void> {
  const { entry, retained } = current();
  if (!entry || !retained || entry.clientInstanceId !== offer.clientInstanceId || retained.clientInstanceId !== offer.clientInstanceId || retained.sessionInstanceId !== entry.session.instanceId || retained.activationGeneration !== offer.owner.activationGeneration || retained.verifiedSurfaceId !== offer.owner.verifiedSurfaceId) return;
  const accepted = await acceptWitnessOfferV1(offer, retained.actions);
  const now = current();
  if (now.entry !== entry || now.retained?.actions !== retained.actions || now.entry.clientInstanceId !== offer.clientInstanceId || now.retained.clientInstanceId !== offer.clientInstanceId || now.retained.sessionInstanceId !== now.entry.session.instanceId || now.retained.activationGeneration !== offer.owner.activationGeneration || now.retained.verifiedSurfaceId !== offer.owner.verifiedSurfaceId) return;
  answer({ kind: "browser-actor-witness-answer", clientInstanceId: offer.clientInstanceId, owner: offer.owner, offerId: offer.offerId, accepted });
}
