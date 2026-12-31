/** 🧰️ Keeps decoded models within both retention budgets, evicting the least recently read entries first. */
export class DecodedModelCache<T> {
  private readonly entries = new Map<string, { model: T; bytes: number }>();
  private retainedBytes = 0;

  private readonly maximumCount: number;
  private readonly maximumBytes: number;

  constructor(maximumCount: number, maximumBytes: number) {
    if (!Number.isSafeInteger(maximumCount) || maximumCount < 0 || !Number.isSafeInteger(maximumBytes) || maximumBytes < 0) {
      throw new RangeError("Invalid decoded model cache capacity");
    }
    this.maximumCount = maximumCount;
    this.maximumBytes = maximumBytes;
  }

  get(key: string): T | undefined {
    const entry = this.entries.get(key);
    if (!entry) return undefined;
    this.entries.delete(key);
    this.entries.set(key, entry);
    return entry.model;
  }

  set(key: string, model: T, bytes: number): void {
    if (!Number.isSafeInteger(bytes) || bytes < 0) throw new RangeError("Invalid decoded model size");
    this.remove(key);
    if (this.maximumCount === 0 || bytes > this.maximumBytes) return;
    while (this.entries.size >= this.maximumCount || this.retainedBytes > this.maximumBytes - bytes) {
      const oldest = this.entries.keys().next();
      if (oldest.done) break;
      this.remove(oldest.value);
    }
    this.entries.set(key, { model, bytes });
    this.retainedBytes += bytes;
  }

  private remove(key: string): void {
    const entry = this.entries.get(key);
    if (!entry) return;
    this.entries.delete(key);
    this.retainedBytes -= entry.bytes;
  }
}
