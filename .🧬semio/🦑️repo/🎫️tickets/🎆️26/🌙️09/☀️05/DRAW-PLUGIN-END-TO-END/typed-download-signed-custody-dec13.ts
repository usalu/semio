/** 🧺 Retains an exact download owner before its page is acknowledged. */
export type SignedDownloadToken = Readonly<{ receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number }>;
export type SignedDownloadMetadata = Readonly<{ filename: string; mimeType: string; encoding: "base64" | "identity"; byteLength: number }>;
export type SignedDownloadCapture<Child, Lifetime> = Readonly<{ token: SignedDownloadToken; metadata: SignedDownloadMetadata; child: Child; lifetime: Lifetime; metadataBytes: string }>;
const signedDownloadKey = (token: SignedDownloadToken) => `${token.receiver}/${token.operation}/${token.generation}/${token.sequence}/${token.attempt}`;

/** 📦 Stores bounded exact custody without replacing a predecessor or its owner. */
export class SignedDownloadCustody<Child, Lifetime> {
  private readonly rows = new Map<string, SignedDownloadCapture<Child, Lifetime>>();
  private readonly observed = new Set<string>();
  constructor(private readonly capacity = 32) {
    if (!Number.isSafeInteger(capacity) || capacity < 1 || capacity > 1024) throw new Error("signed-download-capacity-invalid");
  }
  capture(token: SignedDownloadToken, payload: Uint8Array, child: Child, lifetime: Lifetime): SignedDownloadCapture<Child, Lifetime> {
    if (!Number.isInteger(token.receiver) || token.receiver < 0 || token.receiver > 0xffffffff ||
        typeof token.operation !== "bigint" || token.operation < 1n || token.operation > 0xffffffffffffffffn ||
        typeof token.generation !== "bigint" || token.generation < 0n || token.generation > 0xffffffffffffffffn ||
        !Number.isInteger(token.sequence) || token.sequence < 0 || token.sequence > 0xffffffff ||
        !Number.isInteger(token.attempt) || token.attempt < 0 || token.attempt > 255) throw new Error("signed-download-token-invalid");
    if (payload.byteLength > 65536) throw new Error("signed-download-metadata-too-large");
    const text = new TextDecoder("utf-8", {fatal:true}).decode(payload);
    const value: unknown = JSON.parse(text);
    if (!Array.isArray(value) || value.length !== 4 || typeof value[0] !== "string" || typeof value[1] !== "string" || (value[2] !== null && value[2] !== "identity" && value[2] !== "base64") || !Number.isSafeInteger(value[3]) || value[3] < 0) throw new Error("signed-download-metadata-invalid");
    const key = signedDownloadKey(token), prior = this.rows.get(key);
    if (prior) {
      if (prior.child !== child || prior.lifetime !== lifetime || prior.metadataBytes !== text) throw new Error("signed-download-custody-conflict");
      return prior;
    }
    if (this.rows.size >= this.capacity) throw new Error("signed-download-custody-full");
    const row = Object.freeze({token:Object.freeze({...token}),metadata:Object.freeze({filename:value[0],mimeType:value[1],encoding:value[2] ?? "identity",byteLength:value[3]}),child,lifetime,metadataBytes:text}) as SignedDownloadCapture<Child, Lifetime>;
    this.rows.set(key,row);
    return row;
  }
  find(token: SignedDownloadToken): SignedDownloadCapture<Child, Lifetime> | undefined { return this.rows.get(signedDownloadKey(token)); }
  pending(): readonly SignedDownloadCapture<Child, Lifetime>[] { return [...this.rows].filter(([key]) => !this.observed.has(key)).map(([, row]) => row); }
  observe(row: SignedDownloadCapture<Child, Lifetime>): boolean { const key=signedDownloadKey(row.token); if (this.rows.get(key)!==row) return false; this.observed.add(key); return true; }
  transferred(row: SignedDownloadCapture<Child, Lifetime>): boolean {
    const key=signedDownloadKey(row.token);
    if (this.rows.get(key)!==row) return false;
    this.observed.delete(key);
    return this.rows.delete(key);
  }
  get size(): number { return this.rows.size; }
}
