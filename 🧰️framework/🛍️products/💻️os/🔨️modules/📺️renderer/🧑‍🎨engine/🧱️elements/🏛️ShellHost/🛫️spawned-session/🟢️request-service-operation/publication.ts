import type { BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";

/** 📰️ Whether a guest result reached the shell whole: every history patch taken, every effect done and its view update
 * scheduled. Anything deferred or dropped is `unavailable`, so nobody acknowledges it as applied. */
export type ShellPublicationV1 = "applied" | "unavailable";

/** 📨️ The guest acknowledged the input before the renderer failed to show its result. */
export class BrowserActorPublicationUnconfirmedV1 extends Error {
  constructor(cause?: unknown) {
    super("browser-actor-action: completion unconfirmed", { cause });
  }
}

/** 🗞️ Both window intents and app commands report exactly one publication for the original reply. */
export async function publishAcknowledgedInputV1(
  actions: { acknowledgePublication(result: BrowserActorActionResultV1, status: ShellPublicationV1): boolean; releaseOperationCompletion(result: BrowserActorActionResultV1): boolean },
  result: BrowserActorActionResultV1,
  publish: () => Promise<ShellPublicationV1>,
) {
  let status: ShellPublicationV1 = "unavailable";
  try {
    status = await publish();
    if (status !== "applied" && result.outcome !== "rejected") throw new BrowserActorPublicationUnconfirmedV1();
  } catch (error) {
    actions.releaseOperationCompletion(result);
    throw error instanceof BrowserActorPublicationUnconfirmedV1 ? error : new BrowserActorPublicationUnconfirmedV1(error);
  } finally {
    actions.acknowledgePublication(result, status);
  }
}
