/** 🫧️ The blob side of one hub document socket, without IO: what to ask and send so that the hub holds every image and
 * byte file an edit names, and what to ask so that this device holds what another replica's edit names. Both walk the
 * trees, move in bounded turns and resume by asking again. Rust twin `🔄️sync/🫧️blob-transfer`, shared scenario
 * `🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures`. */
import { BLOB_GET_MAXIMUM, BLOB_QUERY_MAXIMUM } from "../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts";
import type { WireBlobReply, WireBlobRequest } from "../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import { isLeafLink, referenceLineRoots, storedChildren, storedLinkKey, type StoredLink } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { blobLinks, imageLink, unwrapBlob } from "../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";

/** 🚦️ Blobs sent and not yet answered at once. */
export const BLOB_UPLOAD_WINDOW = 8;
/** 👣️ Blobs of a tree read in one turn. */
export const BLOB_WALK_TURN = 256;

/** 📊️ How far an upload is: blobs the hub holds of the blobs the waiting edits name. */
export type BlobUploadStatusV1 = Readonly<{ completed: number; total: number; sentBytes: number; paused: boolean; fault?: string }>;

/** ⛔️ Why a transfer cannot go on as it is; `code` is what a shell words. */
export class BlobTransferFault extends Error {
  readonly code: string;
  readonly hash: string;
  constructor(code: string, hash: string) {
    super(`${code} ${hash}`);
    this.name = "BlobTransferFault";
    this.code = code;
    this.hash = hash;
  }
}

export type BlobLoad = (hash: string) => Promise<Uint8Array | undefined>;

/** 📦️ `bytes` deflated by the platform when that is strictly smaller, otherwise raw. */
async function wrapBlob(bytes: Uint8Array): Promise<Readonly<{ encoding: "raw" | "deflate"; bytes: Uint8Array }>> {
  if (typeof CompressionStream === "function") {
    const deflated = new Uint8Array(await new Response(new Blob([new Uint8Array(bytes)]).stream().pipeThrough(new CompressionStream("deflate-raw"))).arrayBuffer());
    if (deflated.length < bytes.length) return { encoding: "deflate", bytes: deflated };
  }
  return { encoding: "raw", bytes };
}

/** 🔗️ The roots of the images and byte files the canonical reference lines name. A line that cannot be read refuses them all:
 * it is never read as naming nothing. */
export function referenceLineLinks(lines: Iterable<string | null | undefined>): StoredLink[] {
  const roots = referenceLineRoots(lines);
  if (roots === null) throw new BlobTransferFault("blob.references-unreadable", "");
  return roots;
}

/** 🌲️ The link a blob nobody described stands for when it is the root of an image: its bytes name the extent, so the whole
 * tree behind it can be fetched at once. */
function rootLink(hash: string, bytes: Uint8Array): StoredLink | undefined {
  if (bytes.length < 14 || [83, 77, 84, 82, 1].some((byte, at) => bytes[at] !== byte)) return undefined;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const link = imageLink({ width: view.getUint32(5, true), height: view.getUint32(9, true), root: hash });
  try {
    blobLinks(link, bytes);
    return link;
  } catch {
    return undefined;
  }
}

function linksOf(link: StoredLink, bytes: Uint8Array): readonly StoredLink[] {
  const children = storedChildren(link, bytes);
  if (children === null) throw new BlobTransferFault("blob.hash-mismatch", link.hash);
  return children;
}

/** 📤️ Brings the blobs behind the added roots to the hub. */
export class BlobUpload {
  private walk: StoredLink[] = [];
  private readonly seen = new Set<string>();
  private readonly named = new Set<string>();
  private unasked: string[] = [];
  private asked: Readonly<{ request: number; hashes: readonly string[] }> | undefined;
  private absent: string[] = [];
  private readonly flying = new Map<string, number>();
  private held = 0;
  private sentBytes = 0;
  private nextRequest = 0;

  /** ➕️ Names trees. A finished upload that hears of a new one forgets what it did, so the hub is asked again; naming only
   * known ones again changes nothing. */
  add(links: Iterable<StoredLink>): void {
    const named = [...links];
    if (this.complete && named.some((link) => !this.seen.has(storedLinkKey(link)))) this.reset();
    this.enqueue(named);
  }

  private enqueue(links: Iterable<StoredLink>): void {
    for (const link of links) {
      const key = storedLinkKey(link);
      if (this.seen.has(key)) continue;
      this.seen.add(key);
      this.walk.push(link);
    }
  }

  /** 🧹️ Forgets everything but the request counter. */
  reset(): void {
    this.walk = [];
    this.seen.clear();
    this.named.clear();
    this.unasked = [];
    this.asked = undefined;
    this.absent = [];
    this.flying.clear();
    this.held = 0;
    this.sentBytes = 0;
  }

  get complete(): boolean {
    return this.walk.length === 0 && this.unasked.length === 0 && this.asked === undefined && this.absent.length === 0 && this.flying.size === 0;
  }

  /** 🔁️ Whether another turn would do something without a reply. */
  get busy(): boolean {
    return this.walk.length > 0;
  }

  status(paused: boolean, fault?: string): BlobUploadStatusV1 {
    return { completed: this.held, total: this.named.size, sentBytes: this.sentBytes, paused, ...(fault === undefined ? {} : { fault }) };
  }

  /** 👣️ One bounded turn: reads part of the trees from `load`, then answers the frames that are due now. */
  async advance(load: BlobLoad): Promise<WireBlobRequest[]> {
    for (let turn = 0; turn < BLOB_WALK_TURN && this.walk.length > 0; turn++) {
      const link = this.walk[this.walk.length - 1]!;
      let children: readonly StoredLink[] = [];
      if (!isLeafLink(link)) {
        const bytes = await load(link.hash);
        if (bytes === undefined) throw new BlobTransferFault("blob.missing", link.hash);
        children = linksOf(link, bytes);
      }
      this.walk.pop();
      if (!this.named.has(link.hash)) {
        this.named.add(link.hash);
        this.unasked.push(link.hash);
      }
      this.enqueue(children);
    }
    const frames: WireBlobRequest[] = [];
    if (this.walk.length > 0) return frames;
    if (this.asked === undefined && this.unasked.length > 0) {
      const hashes = this.unasked.splice(0, BLOB_QUERY_MAXIMUM);
      this.asked = { request: ++this.nextRequest, hashes };
      frames.push({ Query: this.asked });
    }
    while (this.flying.size < BLOB_UPLOAD_WINDOW && this.absent.length > 0) {
      const hash = this.absent[0]!;
      const bytes = await load(hash);
      if (bytes === undefined) throw new BlobTransferFault("blob.missing", hash);
      const stored = await wrapBlob(bytes);
      this.absent.shift();
      this.flying.set(hash, stored.bytes.length);
      frames.push({ Put: { hash, encoding: stored.encoding, bytes: stored.bytes } });
    }
    return frames;
  }

  /** 📬️ Takes one reply; replies to nothing asked here are ignored. */
  receive(reply: WireBlobReply): void {
    if ("Missing" in reply) {
      if (this.asked?.request !== reply.Missing.request) return;
      const lacking = new Set(reply.Missing.hashes);
      for (const hash of this.asked.hashes) {
        if (lacking.has(hash)) this.absent.push(hash);
        else this.held++;
      }
      this.asked = undefined;
    } else if ("Ack" in reply) {
      const bytes = this.flying.get(reply.Ack.hash);
      if (bytes === undefined) return;
      this.flying.delete(reply.Ack.hash);
      this.held++;
      this.sentBytes += bytes;
    } else if ("Refused" in reply) {
      if (!this.flying.delete(reply.Refused.hash)) return;
      this.absent.unshift(reply.Refused.hash);
      throw new BlobTransferFault(reply.Refused.code, reply.Refused.hash);
    }
  }

  /** 🔌️ A lost socket: everything unanswered is asked again, so what arrived is not sent twice. */
  reconnect(): void {
    this.unasked.push(...(this.asked?.hashes ?? []), ...this.flying.keys(), ...this.absent);
    this.asked = undefined;
    this.flying.clear();
    this.absent = [];
  }
}

/** 📥️ Brings the blobs behind the added roots to this device. */
export class BlobFetch {
  private queue: (readonly [string, StoredLink | undefined])[] = [];
  private readonly seen = new Set<string>();
  private readonly flying = new Map<string, (StoredLink | undefined)[]>();
  absent = 0;

  /** 🔁️ Starts an independent walk only after the previous tree has drained. */
  beginIndependentWalk(): boolean {
    if (!this.complete) return false;
    this.seen.clear();
    return true;
  }

  /** ➕️ Names trees to hold. */
  add(links: Iterable<StoredLink>): void {
    for (const link of links) this.push(link.hash, link);
  }

  /** ➕️ Names single blobs a guest asked for and nobody described. */
  want(hashes: Iterable<string>): void {
    for (const hash of hashes) {
      this.seen.delete(hash);
      this.push(hash, undefined);
    }
  }

  private push(hash: string, link: StoredLink | undefined): void {
    const key = link === undefined ? hash : storedLinkKey(link);
    if (this.seen.has(key)) return;
    this.seen.add(key);
    this.queue.push([hash, link]);
  }

  get complete(): boolean {
    return this.queue.length === 0 && this.flying.size === 0;
  }

  get busy(): boolean {
    return this.flying.size === 0 && this.queue.length > 0;
  }

  private expand(named: StoredLink | undefined, hash: string, bytes: Uint8Array): void {
    const link = named ?? rootLink(hash, bytes);
    if (link !== undefined) for (const child of linksOf(link, bytes)) this.push(child.hash, child);
  }

  /** 👣️ One bounded turn: walks what `load` already holds and answers the next fetch, one at a time. */
  async advance(load: BlobLoad): Promise<WireBlobRequest | undefined> {
    if (this.flying.size > 0) return undefined;
    const hashes: string[] = [];
    for (let turn = 0; turn < BLOB_WALK_TURN && hashes.length < BLOB_GET_MAXIMUM; turn++) {
      const next = this.queue.shift();
      if (next === undefined) break;
      const [hash, link] = next;
      const flying = this.flying.get(hash);
      if (flying !== undefined) {
        flying.push(link);
        continue;
      }
      const bytes = await load(hash);
      if (bytes !== undefined) this.expand(link, hash, bytes);
      else {
        this.flying.set(hash, [link]);
        hashes.push(hash);
      }
    }
    return hashes.length > 0 ? { Get: { hashes } } : undefined;
  }

  /** 📬️ Takes one reply; `store` keeps a blob that hashes to its address. */
  async receive(reply: WireBlobReply, store: (hash: string, bytes: Uint8Array) => Promise<void>): Promise<void> {
    if ("Data" in reply) {
      const links = this.flying.get(reply.Data.hash);
      if (links === undefined) return;
      this.flying.delete(reply.Data.hash);
      let raw: Uint8Array;
      try {
        raw = unwrapBlob(reply.Data.encoding, reply.Data.bytes, reply.Data.hash);
      } catch {
        throw new BlobTransferFault("blob.hash-mismatch", reply.Data.hash);
      }
      await store(reply.Data.hash, raw);
      for (const link of links) this.expand(link, reply.Data.hash, raw);
    } else if ("Absent" in reply) {
      if (this.flying.delete(reply.Absent.hash)) this.absent++;
    } else if ("Refused" in reply) {
      if (this.flying.delete(reply.Refused.hash)) throw new BlobTransferFault(reply.Refused.code, reply.Refused.hash);
    }
  }

  /** 🔌️ A lost socket: the unanswered fetch is asked again. */
  reconnect(): void {
    for (const [hash, links] of this.flying) for (const link of links) this.queue.push([hash, link]);
    this.flying.clear();
  }
}
