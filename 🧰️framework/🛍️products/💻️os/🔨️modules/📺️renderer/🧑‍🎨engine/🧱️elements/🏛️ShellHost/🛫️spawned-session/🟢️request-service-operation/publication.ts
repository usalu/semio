import type { BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShellPublicationV1 } from "./🟦️.ts";

/** 📨️ The guest acknowledged the input before the renderer failed to show its result. */
export class BrowserActorPublicationError extends Error {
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
    if (status !== "applied" && result.outcome !== "rejected") throw new BrowserActorPublicationError();
  } catch (error) {
    actions.releaseOperationCompletion(result);
    throw error instanceof BrowserActorPublicationError ? error : new BrowserActorPublicationError(error);
  } finally {
    actions.acknowledgePublication(result, status);
  }
}
