export type Origin = Readonly<{ receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number }>;
type Entry<P> = { readonly origin: Origin; readonly payload: string; readonly port: P; delivered: boolean };
/** 🪪 Captures a port before acknowledging the page and retains it through delivery. */
export class PreAckCustody<P> {
  private entries = new Map<string, Entry<P>>();
  constructor(private readonly capacity: number, private readonly capture: (origin: Origin) => P) {}
  private key(origin: Origin): string { return `${origin.receiver}/${origin.operation}`; }
  retain(origin: Origin, payload: string): void {
    const key=this.key(origin), prior=this.entries.get(key);
    if (prior) {
      if (prior.origin.generation!==origin.generation || prior.origin.sequence!==origin.sequence || prior.origin.attempt!==origin.attempt || prior.payload!==payload) throw Error("typed-download-identity-conflict");
      return;
    }
    if (this.entries.size>=this.capacity) throw Error("typed-download-custody-full");
    const frozen=Object.freeze({...origin});
    const port=this.capture(frozen);
    this.entries.set(key,{origin:frozen,payload,port,delivered:false});
  }
  take(receiver: number, operation: bigint): Readonly<Entry<P>> | undefined {
    const entry=this.entries.get(`${receiver}/${operation}`);
    if (!entry || entry.delivered) return undefined;
    entry.delivered=true; return entry;
  }
}
