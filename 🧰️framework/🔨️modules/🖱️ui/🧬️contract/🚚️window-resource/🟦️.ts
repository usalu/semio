import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const WINDOW_RESOURCE = schema.const;
const OFFSET = 0xcbf29ce484222325n;
const encoder = new TextEncoder();

/** 🏎️ FNV-1a 64 in four 16-bit limbs, so that a page is hashed without one bigint per byte; the prime is `2^40 + 0x1b3`. @see http://www.isthe.com/chongo/tech/comp/fnv/ */
function hashFrom(hash: bigint, bytes: Uint8Array): bigint {
  const high = Number(hash >> 32n);
  const low = Number(hash & 0xffffffffn);
  let v0 = low & 0xffff, v1 = low >>> 16, v2 = high & 0xffff, v3 = high >>> 16;
  for (let index = 0; index < bytes.length; index += 1) {
    v0 ^= bytes[index]!;
    const t0 = v0 * 0x1b3;
    let t1 = v1 * 0x1b3, t2 = v2 * 0x1b3 + (v0 << 8);
    const t3 = v3 * 0x1b3 + (v1 << 8);
    t1 += t0 >>> 16;
    t2 += t1 >>> 16;
    v0 = t0 & 0xffff;
    v1 = t1 & 0xffff;
    v2 = t2 & 0xffff;
    v3 = (t3 + (t2 >>> 16)) & 0xffff;
  }
  return (BigInt(((v3 << 16) | v2) >>> 0) << 32n) | BigInt(((v1 << 16) | v0) >>> 0);
}

/** 🧵️ Hashes ordered resource bytes without retaining any fragment. */
export function createWindowResourceDigestV1(): Readonly<{ append(bytes: Uint8Array): void; hex(): string }> {
  let hash = OFFSET;
  return {
    append(bytes) { hash = hashFrom(hash, bytes); },
    hex() { return hash.toString(16).padStart(16, "0"); },
  };
}

/** 🔢️ Hashes the UTF-8 bytes of contiguous resource fragments. */
export function windowResourceTextDigest(fragments: readonly string[]): string {
  const digest = createWindowResourceDigestV1();
  for (const fragment of fragments) digest.append(encoder.encode(fragment));
  return digest.hex();
}

export type WindowResource = Readonly<{ key: string; owner: bigint; digest: bigint; bytes: number; pages: number }>;
export type WindowResourcePage = Readonly<{ resource: WindowResource; index: number }>;

export function windowResourceAttemptKey(resource: WindowResource, generation: number): string {
  if (!Number.isInteger(generation) || generation < 0 || generation > WINDOW_RESOURCE.maximumGeneration) {
    throw new RangeError("Invalid resource attempt generation");
  }
  return generation === 0 ? resource.key : resource.key + WINDOW_RESOURCE.attemptSeparator + generation;
}

export function parseWindowResourcePageKey(key: string): Readonly<{ page: WindowResourcePage; generation: number }> | undefined {
  if (!key.startsWith(WINDOW_RESOURCE.prefix)) return;
  const pageAt = key.lastIndexOf(".");
  const request = key.slice(0, pageAt);
  const attemptAt = request.lastIndexOf(WINDOW_RESOURCE.attemptSeparator);
  const resourceKey = attemptAt === -1 ? request : request.slice(0, attemptAt);
  const fields = /^([0-9a-f]{16})\.([0-9a-f]{16})\.([1-9][0-9]*)(?![\s\S])/.exec(resourceKey.slice(WINDOW_RESOURCE.prefix.length));
  const indexText = key.slice(pageAt + 1);
  const generationText = attemptAt === -1 ? undefined : request.slice(attemptAt + WINDOW_RESOURCE.attemptSeparator.length);
  const positive = /^[1-9][0-9]*(?![\s\S])/;
  if (!fields || !positive.test(indexText) || (generationText !== undefined && !positive.test(generationText))) return;
  const bytes = Number(fields[3]);
  const index = Number(indexText);
  const generation = generationText === undefined ? 0 : Number(generationText);
  const pages = Math.ceil(bytes / WINDOW_RESOURCE.pageBytes);
  if (bytes > WINDOW_RESOURCE.maximumBytes || index > pages || generation > WINDOW_RESOURCE.maximumGeneration) return;
  const resource = { key: resourceKey, owner: BigInt("0x" + fields[1]), digest: BigInt("0x" + fields[2]), bytes, pages };
  return { page: { resource, index }, generation };
}

export function parseWindowResourcePage(key: string): WindowResourcePage | undefined {
  const carrier = parseWindowResourcePageKey(key);
  return carrier?.generation === 0 ? carrier.page : undefined;
}

/** 🪪️ The hex owner half of every resource key of one semantic path within one window. */
export function windowResourceOwner(window: string, key: string): string {
  return hashFrom(hashFrom(hashFrom(OFFSET, encoder.encode(window)), Uint8Array.of(0)), encoder.encode(key)).toString(16).padStart(16, "0");
}

/** 🪪️ Verifies the descriptor against the mounted window and semantic node key. */
export function windowResourceMatchesOwner(resource: WindowResource, window: string, key: string): boolean {
  return resource.owner === hashFrom(hashFrom(hashFrom(OFFSET, encoder.encode(window)), Uint8Array.of(0)), encoder.encode(key));
}

/** 📥️ Retains only the contiguous pages of one exact resource until completion. */
export class WindowResourceReader {
  readonly resource: WindowResource;
  private nextPage = 1;
  private hash = OFFSET;
  private chunks: string[] | undefined = [];
  private bytes = 0;

  constructor(resource: WindowResource) { this.resource = resource; }
  get next(): number | undefined { return this.nextPage <= this.resource.pages ? this.nextPage : undefined; }
  get completedBytes(): number { return this.bytes; }

  accept(page: WindowResourcePage, text: string): boolean {
    if (page.resource.key !== this.resource.key || page.index !== this.next || !text || !this.chunks) return false;
    const bytes = encoder.encode(text);
    if (new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes) !== text) return false;
    const end = this.bytes + bytes.length;
    const expected = Math.min(page.index * WINDOW_RESOURCE.pageBytes, this.resource.bytes);
    const terminal = page.index === this.resource.pages;
    if (end > expected || end < expected - (terminal ? 0 : 3)) return false;
    const hash = hashFrom(this.hash, bytes);
    if (terminal && hash !== this.resource.digest) return false;
    this.bytes = end;
    this.hash = hash;
    this.chunks.push(text);
    this.nextPage++;
    return true;
  }

  complete(): string | undefined { return this.next === undefined ? this.chunks?.join("") : undefined; }

  take(): string | undefined {
    const source = this.complete();
    if (source !== undefined) this.chunks = undefined;
    return source;
  }
}
