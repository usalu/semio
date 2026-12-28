/** 🎟️ Carries an explicitly selected file's exact admitted operation through its lifecycle. */
type Token = { operation: bigint; generation: bigint };
type Row<Plugin, Owner> = { plugin: Plugin; instance: number; owner: Owner; current: () => boolean; token?: Token; settled: Promise<void>; resolve: () => void; terminal: Set<bigint>; claimed: Set<string>; overflow: boolean };
type Claim<Plugin> = { plugin: Plugin; instance: number; token: Token };
export class SelectedFileOperationsV1<Plugin, Owner> {
  readonly #rows = new Set<Row<Plugin, Owner>>();
  readonly #claims = new Set<Claim<Plugin>>();
  readonly limit: number;
  constructor(limit = 32) { this.limit = limit; }
  begin(plugin: Plugin, instance: number, owner: Owner, current: () => boolean): { finish(token?: Token): void } | undefined {
    this.#sweep();
    if (!current() || this.#rows.size >= this.limit) return undefined;
    let resolve!: () => void;
    const settled = new Promise<void>(done => { resolve = done; });
    const row: Row<Plugin, Owner> = { plugin, instance, owner, current, settled, resolve, terminal: new Set(), claimed: new Set(), overflow: false };
    this.#rows.add(row);
    let finished = false;
    return { finish: token => {
      if (finished) return;
      finished = true;
      if (row.overflow) throw new Error("selected-file.completion-capacity");
      if (!this.#rows.has(row)) return;
      if (token && row.claimed.has(this.#key(token))) { this.#remove(row); throw new Error("selected-file.duplicate-operation"); }
      if (!token || !current() || (row.terminal.has(token.operation) && !this.#hasClaim(row, token))) { this.#remove(row); return; }
      row.token = token;
      resolve();
    } };
  }
  async claim(plugin: Plugin, instance: number, token: Token): Promise<Owner | undefined> {
    this.#sweep();
    const candidates = [...this.#rows].filter(row => row.plugin === plugin && row.instance === instance);
    const matching = () => candidates.filter(row => this.#rows.has(row) && row.current() && row.token?.operation === token.operation && row.token.generation === token.generation);
    let matches = matching();
    if (matches.length === 0) {
      if (this.#claims.size >= this.limit) return undefined;
      const claim = { plugin, instance, token };
      this.#claims.add(claim);
      try {
        while (matches.length === 0) {
          const pending = candidates.filter(row => this.#rows.has(row) && !row.token);
          if (pending.length === 0) break;
          await Promise.race(pending.map(row => row.settled));
          matches = matching();
        }
      }
      finally { this.#claims.delete(claim); }
    }
    if (matches.length !== 1) return undefined;
    const row = matches[0]!;
    for (const other of candidates) if (other !== row && this.#rows.has(other) && !other.token) {
      if (other.claimed.size >= this.limit && !other.claimed.has(this.#key(token))) { other.overflow = true; this.#remove(other); }
      else other.claimed.add(this.#key(token));
    }
    this.#remove(row);
    return row.owner;
  }
  /** 🏁️ Retires terminal operations only after their completion effects were processed. */
  retire(plugin: Plugin, instance: number, operation: bigint): void {
    this.#sweep();
    for (const row of this.#rows) {
      if (row.plugin !== plugin || row.instance !== instance) continue;
      if (row.token) {
        if (row.token.operation === operation && !this.#hasClaim(row, row.token)) this.#remove(row);
      } else if (row.terminal.size < this.limit || row.terminal.has(operation)) row.terminal.add(operation);
      else { row.overflow = true; this.#remove(row); }
    }
  }
  #hasClaim(row: Row<Plugin, Owner>, token: Token): boolean {
    return [...this.#claims].some(claim => claim.plugin === row.plugin && claim.instance === row.instance && claim.token.operation === token.operation && claim.token.generation === token.generation);
  }
  #key(token: Token): string { return `${token.operation}:${token.generation}`; }
  #sweep(): void { for (const row of this.#rows) if (!row.current()) this.#remove(row); }
  #remove(row: Row<Plugin, Owner>): void { if (this.#rows.delete(row)) row.resolve(); }
}
