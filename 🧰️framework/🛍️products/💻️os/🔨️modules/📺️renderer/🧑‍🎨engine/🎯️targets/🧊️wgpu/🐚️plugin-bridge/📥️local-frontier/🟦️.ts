/** 📥 Reads and ACKs a bounded current actor frontier through its original channel. */
import type { AppChannelClient } from "@semio-tech/framework/app-channel";
import { decodeLocalInteractionCaptureJson, LOCAL_INTERACTION_CAPTURE_MAX_BYTES, localInteractionIdentityEquals, type LocalInteractionIdentity } from "@semio-tech/framework/replication";

export async function readDocumentFrontier(channel: Pick<AppChannelClient, "readLocalInteractionPages">, instance: number, current: () => boolean, signal?: AbortSignal): Promise<LocalInteractionIdentity> {
  const requireCurrent = () => { if (!current()) throw new Error("local-interaction.retired"); };
  requireCurrent();
  const pages: Uint8Array[] = [];
  let length = 0;
  const identity = await channel.readLocalInteractionPages(async page => {
    requireCurrent();
    length += page.bytes.length;
    if (length > LOCAL_INTERACTION_CAPTURE_MAX_BYTES) throw new Error("local-interaction.capture-length");
    pages.push(Uint8Array.from(page.bytes));
  }, signal);
  requireCurrent();
  const bytes = new Uint8Array(length);
  let offset = 0;
  for (const page of pages) { bytes.set(page, offset); offset += page.length; }
  const capture = decodeLocalInteractionCaptureJson(bytes);
  if (identity.appInstanceId !== instance || !localInteractionIdentityEquals(capture.identity, identity)) throw new Error("local-interaction.capture-authority");
  return capture.identity;
}
