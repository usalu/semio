/** 🚚️ The blob transfers of one open document: edits that name images or byte files wait until the hub holds their blobs,
 * what other replicas' edits name is fetched into the browser blob store, and a folder document's blobs go to the dev route
 * before its archive names them. */
import { encodeClientFrame } from "@semio-tech/framework-replication";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { decodeHubRejectionMessagesV1 } from "../../../../../🟦️";
import { BLOB_MISSING_REFUSAL_CODE } from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts";
import type { WireBlobReply, WireBlobRequest } from "../../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import type { StoredLink } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { BlobStoreFault, browserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { type ArtifactState, artifacts, emitEvent } from "../../🧾️document-state/🟦️.ts";
import { setStatus } from "../../🚦️document-status/🟦️.ts";
import { BLOB_WANT_CHANNEL, type BlobWantMessage } from "../🙋️want/🟦️.ts";
import { BlobFetch, BlobTransferFault, BlobUpload, referenceLineLinks } from "../🟦️.ts";

/** 🔂️ How often in a row a hub may miss blobs it was just sent before the upload stops and waits. */
const BLOB_MISSING_RETRIES = 3;
const BLOB_MEDIA_TYPE = "application/octet-stream";

type Transfers = {
  readonly upload: BlobUpload;
  readonly fetch: BlobFetch;
  readonly held: Set<string>;
  paused: boolean;
  fault: string | undefined;
  misses: number;
  chain: Promise<void>;
  resume: () => void;
};

const transfers = new WeakMap<ArtifactState, Transfers>();
let shared: ReturnType<typeof browserBlobStore> | undefined;
const store = (): ReturnType<typeof browserBlobStore> => (shared ??= browserBlobStore({ factory: globalThis.indexedDB }));
const load = async (hash: string): Promise<Uint8Array | undefined> => (await store().get(hash))?.bytes;
const listeners = new Set<(hash: string) => void>();

/** 👂️ Hears every blob a fetch stored. */
export function onBlobFetched(listener: (hash: string) => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

function transfersOf(state: ArtifactState): Transfers {
  let owner = transfers.get(state);
  if (!owner) {
    owner = { upload: new BlobUpload(), fetch: new BlobFetch(), held: new Set(), paused: false, fault: undefined, misses: 0, chain: Promise.resolve(), resume: idle };
    transfers.set(state, owner);
  }
  return owner;
}

const live = (state: ArtifactState): boolean => !state.closed && state.hubActorReady && state.socket?.readyState === WebSocket.OPEN;

function send(state: ArtifactState, request: WireBlobRequest): void {
  if (state.socket?.readyState === WebSocket.OPEN) state.socket.send(encodeClientFrame({ Blob: request }, "command"));
}

function publish(state: ArtifactState, owner: Transfers): void {
  setStatus(state, { blobUpload: owner.upload.complete ? undefined : owner.upload.status(owner.paused, owner.fault) });
}

function refuse(state: ArtifactState, owner: Transfers, error: unknown): void {
  const code = error instanceof BlobTransferFault || error instanceof BlobStoreFault ? error.code : "blob.failed";
  console.error("[backbone-worker] blob transfer stopped", state.config.documentId, error);
  owner.fault = code;
  emitEvent(state, { kind: "conflict", message: code });
}

/** 🔗️ Runs one step after every earlier one of this document; a failure stops the upload and keeps the edits. */
function queue(state: ArtifactState, owner: Transfers, step: () => Promise<void>): void {
  owner.chain = owner.chain.then(step).catch((error) => {
    refuse(state, owner, error);
    publish(state, owner);
  });
}

async function pump(state: ArtifactState, owner: Transfers): Promise<void> {
  if (!live(state)) return;
  const request = await owner.fetch.advance(load);
  if (request) send(state, request);
  if (owner.fetch.busy) setTimeout(() => queue(state, owner, () => pump(state, owner)), 0);
  if (owner.paused || owner.fault !== undefined || owner.resume === idle) return;
  for (const frame of await owner.upload.advance(load)) send(state, frame);
  if (owner.upload.busy) setTimeout(() => queue(state, owner, () => pump(state, owner)), 0);
  if (!owner.upload.complete) return publish(state, owner);
  const resume = owner.resume;
  owner.resume = idle;
  resume();
}

/** 💤️ No edit waits for an upload. */
function idle(): void {}

const linkLine = (state: ArtifactState, envelope: MutationEnvelope): string | undefined => state.exactLocalEnvelopes.get(envelope)?.envelope.references;

/** 🔎️ The trees `lines` name; `undefined`, reported once, when one of them cannot be read. */
function namedImages(state: ArtifactState, lines: readonly (string | undefined)[]): StoredLink[] | undefined {
  try {
    return referenceLineLinks(lines);
  } catch (error) {
    const owner = transfersOf(state);
    if (owner.fault !== "blob.references-unreadable") refuse(state, owner, error);
    return undefined;
  }
}

/** ⏸️ Whether the hub holds everything `envelopes` name. When it does not, their upload starts and `resume` runs once it
 * finished; nothing of the waiting outbox may be sent before. */
export function hubImagesHeld(state: ArtifactState, envelopes: readonly MutationEnvelope[], resume: () => void): boolean {
  const links = namedImages(state, envelopes.map((envelope) => linkLine(state, envelope)));
  if (links === undefined) return false;
  if (links.length === 0) return true;
  const owner = transfersOf(state), waiting = links.filter((link) => !owner.held.has(link.hash));
  if (waiting.length === 0) return true;
  owner.resume = () => {
    for (const link of waiting) owner.held.add(link.hash);
    publish(state, owner);
    resume();
  };
  queue(state, owner, async () => {
    if (owner.upload.complete && waiting.every((link) => owner.held.has(link.hash))) return;
    owner.upload.add(waiting);
    await pump(state, owner);
  });
  return false;
}

/** 📥️ Fetches what another replica's edits name. */
export function fetchRemoteImages(state: ArtifactState, lines: readonly (string | undefined)[]): void {
  const links = namedImages(state, lines);
  if (!links?.length) return;
  const owner = transfersOf(state);
  queue(state, owner, async () => {
    owner.fetch.add(links);
    await pump(state, owner);
  });
}

/** 🙋️ Fetches single blobs a guest asked for and this device lacks. */
export function fetchWantedBlob(state: ArtifactState, hash: string): void {
  const owner = transfersOf(state);
  queue(state, owner, async () => {
    owner.fetch.want([hash]);
    await pump(state, owner);
  });
}

/** 📬️ One blob reply of the hub. */
export function receiveBlobReply(state: ArtifactState, reply: WireBlobReply): void {
  const owner = transfersOf(state);
  queue(state, owner, async () => {
    if ("Data" in reply || "Absent" in reply) {
      await owner.fetch.receive(reply, async (hash, bytes) => {
        await store().cache([{ hash, mediaType: BLOB_MEDIA_TYPE, bytes }]);
        for (const listener of listeners) listener(hash);
      });
    } else {
      owner.upload.receive(reply);
      publish(state, owner);
    }
    await pump(state, owner);
  });
}

/** 🔌️ A new socket: what was not answered is asked again and a fault is forgotten. */
export function resumeBlobTransfers(state: ArtifactState): void {
  const owner = transfers.get(state);
  if (!owner) return;
  queue(state, owner, async () => {
    owner.fault = undefined;
    owner.misses = 0;
    owner.upload.reconnect();
    owner.fetch.reconnect();
    await pump(state, owner);
  });
}

/** ⏯️ A person pauses or resumes the upload. */
export function setBlobUploadPaused(state: ArtifactState, paused: boolean): void {
  const owner = transfersOf(state);
  owner.paused = paused;
  if (paused) publish(state, owner);
  else {
    resumeBlobTransfers(state);
    queue(state, owner, async () => publish(state, owner));
  }
}

/** 🔎️ Whether the hub refused a batch only for blobs it does not hold. */
export function refusedForMissingBlobs(messages: ArrayLike<number>): boolean {
  return decodeHubRejectionMessagesV1(Uint8Array.from(messages))?.some((message) => (message as { code?: unknown }).code === BLOB_MISSING_REFUSAL_CODE) ?? false;
}

/** 📭️ The hub lacks blobs of a sent batch: they are asked about again before the batch is sent again. After
 * {@link BLOB_MISSING_RETRIES} misses in a row the upload waits for a person or a new socket. */
export function forgetHeldImages(state: ArtifactState, sent: readonly MutationEnvelope[]): void {
  const owner = transfersOf(state);
  for (const link of namedImages(state, sent.map((envelope) => linkLine(state, envelope))) ?? []) owner.held.delete(link.hash);
  owner.upload.reset();
  if (++owner.misses >= BLOB_MISSING_RETRIES) {
    owner.fault = BLOB_MISSING_REFUSAL_CODE;
    emitEvent(state, { kind: "conflict", message: BLOB_MISSING_REFUSAL_CODE });
  }
}

/** ✅️ A batch was accepted: the run of misses ends. */
export function noteImagesAccepted(state: ArtifactState): void {
  const owner = transfers.get(state);
  if (owner) owner.misses = 0;
}

/** 🙋️ Answers the page's guests that lack a blob: every open hub document asks its space, and the one that holds it says so. */
export function serveBlobWants(): void {
  if (typeof BroadcastChannel !== "function") return;
  const channel = new BroadcastChannel(BLOB_WANT_CHANNEL), wanted = new Set<string>();
  onBlobFetched((hash) => {
    if (wanted.delete(hash)) channel.postMessage({ kind: "have", hash } satisfies BlobWantMessage);
  });
  channel.onmessage = ({ data }: MessageEvent<BlobWantMessage>) => {
    if (data?.kind !== "want" || !/^[0-9a-f]{64}$/.test(data.hash)) return;
    wanted.add(data.hash);
    void load(data.hash).then((held) => {
      if (held && wanted.delete(data.hash)) channel.postMessage({ kind: "have", hash: data.hash } satisfies BlobWantMessage);
      for (const state of artifacts.values()) if (live(state)) fetchWantedBlob(state, data.hash);
    });
  };
}
