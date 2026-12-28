/** 🗃️ The images one page holds by content digest, shared by every surface that paints them: what a mounted surface names stays, unused images stay up to a byte budget, and one surface at a time asks for a missing one.
 *
 * 🧱️ Child module of {@link ../../🟦️.tsx | Interpreter}; importers import this module directly.
 */

/** 💾️ The bytes of unused images a page keeps. */
export const SCENE_IMAGE_SPARE_BYTES = 64 * 1024 * 1024;

/** 🔂️ How long an asked image may get no answer at all before the surface asks for it anew: a request can be lost while a
 * document loads, and no later change may come to send it again. */
export const SCENE_IMAGE_STALL_MILLISECONDS = 5000;

/** ⌛️ How long a claim without any answer keeps other surfaces from asking. */
export const SCENE_IMAGE_CLAIM_MILLISECONDS = 3000;

type Claim = { readonly holder: object; at: number };

/** 🖼️ Base64 image texts by digest; `holder` is the identity of one mounted surface. */
export class SceneImageCache {
  private readonly images = new Map<string, string>();
  private readonly named = new Map<object, readonly string[]>();
  private readonly claims = new Map<string, Claim>();
  private readonly stopped = new Set<string>();
  private readonly listeners = new Set<() => void>();
  private version = 0;

  private readonly spare: number;
  private readonly now: () => number;
  constructor(spare = SCENE_IMAGE_SPARE_BYTES, now: () => number = () => Date.now()) {
    this.spare = spare;
    this.now = now;
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  /** 🔢️ Moves when an image arrived, a claim was given up or loading was cancelled or resumed. */
  readonly revision = (): number => this.version;

  has(digest: string): boolean {
    return this.images.has(digest);
  }

  /** 🔍️ The image of `digest`; a read makes it the most recently used one. */
  get(digest: string): string | undefined {
    const data = this.images.get(digest);
    if (data !== undefined) {
      this.images.delete(digest);
      this.images.set(digest, data);
    }
    return data;
  }

  private changed(): void {
    this.version += 1;
    queueMicrotask(() => {
      for (const listener of [...this.listeners]) listener();
    });
  }

  private trim(): void {
    const kept = new Set([...this.named.values()].flat());
    const unused = [...this.images].filter(([digest]) => !kept.has(digest));
    let bytes = unused.reduce((total, [, data]) => total + data.length, 0);
    for (const [digest, data] of unused) {
      if (bytes <= this.spare) return;
      this.images.delete(digest);
      bytes -= data.length;
    }
  }

  put(digest: string, data: string): void {
    this.claims.delete(digest);
    if (this.images.has(digest)) return;
    this.images.set(digest, data);
    this.trim();
    this.changed();
  }

  /** 📌️ Keeps every digest of `digests` for as long as `holder` names it. */
  name(holder: object, digests: readonly string[]): void {
    this.named.set(holder, digests);
    this.trim();
  }

  cancelled(digest: string): boolean {
    return this.stopped.has(digest) && !this.images.has(digest);
  }

  /** ✋️ Nobody asks for `digests` until they are resumed. */
  cancel(digests: readonly string[]): void {
    for (const digest of digests) {
      this.stopped.add(digest);
      this.claims.delete(digest);
    }
    this.changed();
  }

  resume(digests: readonly string[]): void {
    if (digests.filter((digest) => this.stopped.delete(digest)).length > 0) this.changed();
  }

  /** 🙋️ Whether `holder` is the one to ask for `digest`: it is not cancelled, and nobody else asks or whoever does got no answer for a while. */
  claim(holder: object, digest: string): boolean {
    if (this.stopped.has(digest)) return false;
    const claim = this.claims.get(digest);
    const now = this.now();
    if (claim && claim.holder !== holder && now - claim.at < SCENE_IMAGE_CLAIM_MILLISECONDS) return false;
    if (claim?.holder !== holder) this.claims.set(digest, { holder, at: now });
    return true;
  }

  /** 💓️ An answer reached `holder`: its claims stay its own. */
  answered(holder: object): void {
    const now = this.now();
    for (const claim of this.claims.values()) if (claim.holder === holder) claim.at = now;
  }

  /** 🤲️ Gives up every claim of `holder` that `keep` does not name. */
  unclaim(holder: object, keep: ReadonlySet<string> = new Set()): void {
    let freed = false;
    for (const [digest, claim] of this.claims) {
      if (claim.holder !== holder || keep.has(digest)) continue;
      this.claims.delete(digest);
      freed = true;
    }
    if (freed) this.changed();
  }

  /** 👋️ Forgets an unmounted `holder`. */
  forget(holder: object): void {
    this.named.delete(holder);
    this.unclaim(holder);
    this.trim();
  }
}

/** 📚️ The one cache of this page. */
export const sceneImageCache = new SceneImageCache();
